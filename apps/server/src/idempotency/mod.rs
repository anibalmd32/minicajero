//! `Idempotency-Key` (ADR-0011, ADR-0015): un reintento de red no repite la operación.
//!
//! - Misma clave y mismo cuerpo: devuelve la respuesta guardada.
//! - Misma clave y otro cuerpo: 409.
//! - Misma clave con la petición original en curso: 409 «en curso» (bloqueo consultivo de la transacción).
//! - La respuesta se guarda en la misma transacción que la operación: si la operación se revierte, no queda.
//! - Retención de 48 horas.
//!
//! Uso en un servicio, dentro de su transacción:
//! `if let Some(replayed) = idempotency::begin(&mut tx, &scope, key).await? { return Ok(replayed); }`
//! `let value = operación(&mut tx).await?;`
//! `let response = idempotency::finish(&mut tx, &scope, key, Status::Created, &value).await?;`
//! y después el `COMMIT`.
//!
//! No se usa en respuestas con secretos (códigos de vínculo, tokens): quedarían guardadas en la base.

mod request;
mod response;

use rocket::http::Status;
use serde::Serialize;

pub use request::{IdempotencyHeader, IdempotencyKey, IdempotencyRequest};
pub use response::IdempotentResponse;

use crate::errors::ApiError;
use crate::repositories::idempotency_keys::{self, StoredRecord};
use crate::scope::BusinessScope;
use crate::security::secrets::constant_time_eq;
use sqlx::PgConnection;

fn conflict(message: &str) -> ApiError {
    ApiError::Conflict {
        message: message.to_owned(),
        details: None,
    }
}

async fn replay(
    tx: &mut PgConnection,
    scope: &BusinessScope,
    request: &IdempotencyRequest,
) -> Result<Option<IdempotentResponse>, ApiError> {
    if !idempotency_keys::try_lock(tx, scope, request.key).await? {
        return Err(conflict("Una petición con esta Idempotency-Key está en curso"));
    }
    let Some(stored) = idempotency_keys::find(tx, scope, request.key).await? else {
        return Ok(None);
    };
    if !constant_time_eq(&stored.request_hash, &request.request_hash) {
        return Err(conflict("Esta Idempotency-Key ya se usó con otros datos"));
    }
    Ok(Some(IdempotentResponse::replayed(&stored)))
}

/// Primer paso, dentro de la transacción de la operación: bloquea la clave y, si ya hay respuesta guardada
/// para el mismo cuerpo, la devuelve (`Some`): el llamador responde con ella sin repetir la operación.
/// Sin clave devuelve `None`.
pub async fn begin(
    tx: &mut PgConnection,
    scope: &BusinessScope,
    request: Option<&IdempotencyRequest>,
) -> Result<Option<IdempotentResponse>, ApiError> {
    match request {
        Some(request) => replay(tx, scope, request).await,
        None => Ok(None),
    }
}

/// Segundo paso, tras la operación y antes del `COMMIT`: guarda la respuesta en la misma transacción.
pub async fn finish<T: Serialize>(
    tx: &mut PgConnection,
    scope: &BusinessScope,
    request: Option<&IdempotencyRequest>,
    status: Status,
    value: &T,
) -> Result<IdempotentResponse, ApiError> {
    let body =
        serde_json::to_value(value).map_err(|error| ApiError::Internal(format!("respuesta idempotente: {error}")))?;
    let response = IdempotentResponse::fresh(status, body);
    if let Some(request) = request {
        let record = StoredRecord {
            request_hash: request.request_hash.clone(),
            status_code: i16::try_from(status.code).unwrap_or(200),
            response: response.body.clone(),
        };
        idempotency_keys::insert(tx, scope, request.key, &record).await?;
    }
    Ok(response)
}
