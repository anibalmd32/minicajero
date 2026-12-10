use rocket::http::Status;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

use super::validation::{CustomerData, validate_customer};
use super::{document_of, load_customer, not_found};
use crate::db;
use crate::dto::changes::EntityChangedPayload;
use crate::errors::{ApiError, ErrorDetails, is_unique_violation};
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::ChangeAction;
use crate::repositories::customers;
use crate::scope::{BusinessScope, CustomerId};
use crate::services::inputs::as_object;

const DOCUMENT_INDEX: &str = "customers_document_key";

fn duplicate_document(data: &CustomerData) -> ApiError {
    let document = document_of(data.doc_type, &data.doc_number);
    ApiError::Conflict {
        message: format!("Ya existe un cliente con el documento {document}"),
        details: Some(ErrorDetails::from([(
            "doc_number".to_owned(),
            format!("El documento {document} ya está registrado"),
        )])),
    }
}

fn changed(id: CustomerId, action: ChangeAction) -> Event {
    Event::CustomerChanged(EntityChangedPayload { id: id.0, action })
}

async fn ensure_document_free(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &CustomerData,
    own: Option<CustomerId>,
) -> Result<(), ApiError> {
    let existing = customers::find_id_by_document(conn, scope, data.doc_type.as_str(), &data.doc_number).await?;
    match existing {
        Some(existing) if Some(existing) != own => Err(duplicate_document(data)),
        _ => Ok(()),
    }
}

fn map_unique(error: sqlx::Error, data: &CustomerData) -> ApiError {
    if is_unique_violation(&error, DOCUMENT_INDEX) {
        return duplicate_document(data);
    }
    error.into()
}

/// Registra un cliente; 409 si el documento ya existe en el negocio.
pub async fn create_customer(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let data = validate_customer(as_object(body)?)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    ensure_document_free(&mut tx, scope, &data, None).await?;
    let id = customers::insert(&mut tx, scope, &data.to_record())
        .await
        .map_err(|error| map_unique(error, &data))?;
    pending
        .record(&mut tx, scope, changed(id, ChangeAction::Created))
        .await?;
    let customer = load_customer(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Created, &customer).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}

/// Reemplaza los datos de un cliente; 404 si no es del negocio y 409 si el documento es de otro cliente.
pub async fn update_customer(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: CustomerId,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let data = validate_customer(as_object(body)?)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    load_customer(&mut tx, scope, id).await?;
    ensure_document_free(&mut tx, scope, &data, Some(id)).await?;
    let updated = customers::update(&mut tx, scope, id, &data.to_record())
        .await
        .map_err(|error| map_unique(error, &data))?;
    if updated {
        pending
            .record(&mut tx, scope, changed(id, ChangeAction::Updated))
            .await?;
    }
    let customer = load_customer(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &customer).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}

fn has_invoices(count: i64) -> ApiError {
    let label = match count {
        1 => "1 factura registrada".to_owned(),
        count => format!("{count} facturas registradas"),
    };
    ApiError::Conflict {
        message: format!("No se puede eliminar el cliente porque tiene {label}"),
        details: None,
    }
}

/// Elimina un cliente sin facturas; 404 si no es del negocio y 409 si tiene facturas.
pub async fn delete_customer(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: CustomerId,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let invoices = customers::invoice_count(&mut tx, scope, id).await?;
    if invoices > 0 {
        return Err(has_invoices(invoices));
    }
    if !customers::delete(&mut tx, scope, id).await? {
        return Err(not_found());
    }
    pending
        .record(&mut tx, scope, changed(id, ChangeAction::Deleted))
        .await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::NoContent, &()).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
