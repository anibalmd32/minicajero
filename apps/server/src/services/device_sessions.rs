//! Sesiones de dispositivo: token opaco de 32 bytes (en la base solo su SHA-256), cupo y autenticación.

use sqlx::{PgConnection, PgPool};

use crate::errors::ApiError;
use crate::events::{DeviceLinkedPayload, DeviceRevokedPayload, Event, PendingEvents};
use crate::models::{DeviceOrigin, Platform};
use crate::repositories::{businesses, devices};
use crate::scope::{BusinessScope, DeviceId, UserId};
use crate::security::secrets::{base64url, random_bytes, sha256};

const TOKEN_BYTES: usize = 32;
const MAX_TOKEN_LENGTH: usize = 64;

/// Dispositivo que se da de alta.
pub struct DeviceRequest<'a> {
    pub user_id: Option<UserId>,
    pub name: &'a str,
    pub platform: Platform,
    pub origin: DeviceOrigin,
}

/// Sesión emitida: el token se entrega una sola vez.
pub struct IssuedSession {
    pub device_id: DeviceId,
    pub token: String,
}

/// Dispositivo autenticado por su token.
#[derive(Debug, Clone, Copy)]
pub struct AuthenticatedDevice {
    pub scope: BusinessScope,
    pub device_id: DeviceId,
    pub user_id: Option<UserId>,
}

/// Hash con el que se busca un token recibido.
pub fn token_hash(token: &str) -> Vec<u8> {
    sha256(token.as_bytes())
}

/// Bloquea la fila del negocio y comprueba que quede cupo. Dos altas simultáneas se serializan aquí.
pub async fn ensure_capacity(conn: &mut PgConnection, scope: &BusinessScope) -> Result<(), ApiError> {
    let max = businesses::lock_max_devices(conn, scope)
        .await?
        .ok_or_else(|| ApiError::NotFound("El negocio no existe".into()))?;
    if devices::count_active(conn, scope).await? >= i64::from(max) {
        return Err(ApiError::Conflict {
            message: format!("Ya hay {max} dispositivos vinculados. Revoca uno para vincular otro"),
            details: None,
        });
    }
    Ok(())
}

/// Comprueba el cupo y crea el dispositivo y su token dentro de la transacción del llamador.
pub async fn issue_device_session(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    request: &DeviceRequest<'_>,
) -> Result<IssuedSession, ApiError> {
    ensure_capacity(conn, scope).await?;
    let token = base64url(&random_bytes::<TOKEN_BYTES>()?);
    let hash = token_hash(&token);
    let device = devices::NewDevice {
        user_id: request.user_id,
        name: request.name,
        platform: request.platform,
        origin: request.origin,
        token_hash: &hash,
    };
    let device_id = devices::insert(conn, scope, &device).await?;
    Ok(IssuedSession { device_id, token })
}

/// Dispositivo vigente de un token, anotando su uso. `None` si el token no vale.
pub async fn authenticate(pool: &PgPool, token: &str) -> Result<Option<AuthenticatedDevice>, ApiError> {
    if token.is_empty() || token.len() > MAX_TOKEN_LENGTH {
        return Ok(None);
    }
    let mut conn = pool.acquire().await?;
    let Some(row) = devices::find_active_by_token_hash(&mut conn, &token_hash(token)).await? else {
        return Ok(None);
    };
    let scope = BusinessScope::for_device(row.business_id, row.id);
    devices::touch(&mut conn, &scope, row.id).await?;
    Ok(Some(AuthenticatedDevice {
        scope,
        device_id: row.id,
        user_id: row.user_id,
    }))
}

/// Emite la sesión y escribe `device.linked` en la misma transacción.
pub async fn issue_and_announce(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    request: &DeviceRequest<'_>,
) -> Result<IssuedSession, ApiError> {
    let session = issue_device_session(conn, scope, request).await?;
    let event = Event::DeviceLinked(DeviceLinkedPayload {
        id: session.device_id,
        name: request.name.to_owned(),
        platform: request.platform,
        origin: request.origin,
    });
    pending
        .record(conn, &scope.with_device(session.device_id), event)
        .await?;
    Ok(session)
}

/// Escribe `device.revoked` para cada dispositivo revocado.
pub async fn announce_revoked(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    revoked: &[DeviceId],
) -> Result<(), ApiError> {
    for id in revoked {
        let event = Event::DeviceRevoked(DeviceRevokedPayload { id: *id });
        pending.record(conn, scope, event).await?;
    }
    Ok(())
}
