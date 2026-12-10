//! Entrar con correo y contraseña, salir y cambiar la contraseña.

mod input;

use sqlx::PgPool;

pub use input::{LoginInput, PasswordChangeInput, parse_login, parse_password_change};

use crate::db;
use crate::dto::session::{SessionBody, SessionCreatedBody};
use crate::errors::{ApiError, ErrorDetails};
use crate::events::{EventBus, PendingEvents};
use crate::models::DeviceOrigin;
use crate::repositories::{devices, link_codes, users};
use crate::scope::{BusinessScope, DeviceId, UserId};
use crate::security::password::{hash_password, verify_password};
use crate::services::device_sessions::{AuthenticatedDevice, DeviceRequest, announce_revoked, issue_and_announce};
use crate::services::session_view::{load_session, session_created};

const WRONG_CREDENTIALS: &str = "Correo o contraseña incorrectos";

/// Comprueba la contraseña (en tiempo constante aunque el correo no exista) y crea un dispositivo.
pub async fn login(pool: &PgPool, bus: &EventBus, input: LoginInput) -> Result<SessionCreatedBody, ApiError> {
    let credentials = users::find_credentials(&mut *pool.acquire().await?, &input.email).await?;
    let stored = credentials.as_ref().map(|user| user.password_hash.clone());
    let valid = verify_password(input.password, stored).await?;
    let user = credentials
        .filter(|_| valid)
        .ok_or_else(|| ApiError::Unauthorized(WRONG_CREDENTIALS.into()))?;
    let scope = BusinessScope::system(user.business_id);
    let request = DeviceRequest {
        user_id: Some(user.id),
        name: &input.device_name,
        platform: input.platform,
        origin: DeviceOrigin::Login,
    };
    let mut tx = db::begin(pool).await?;
    let mut pending = PendingEvents::lock(&mut tx, &scope).await?;
    let session = issue_and_announce(&mut tx, &mut pending, &scope, &request).await?;
    let body = session_created(&mut tx, &scope.with_device(session.device_id), session.token).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(body)
}

/// Sesión del dispositivo actual.
pub async fn current_session(pool: &PgPool, device: &AuthenticatedDevice) -> Result<SessionBody, ApiError> {
    let mut conn = pool.acquire().await?;
    load_session(&mut conn, &device.scope).await
}

/// Revoca el dispositivo actual.
pub async fn logout(pool: &PgPool, bus: &EventBus, device: &AuthenticatedDevice) -> Result<DeviceId, ApiError> {
    let mut tx = db::begin(pool).await?;
    let mut pending = PendingEvents::lock(&mut tx, &device.scope).await?;
    if devices::revoke(&mut tx, &device.scope, device.device_id).await? {
        announce_revoked(&mut tx, &mut pending, &device.scope, &[device.device_id]).await?;
    }
    pending.commit_and_publish(tx, bus).await?;
    Ok(device.device_id)
}

/// Cambia la contraseña del dueño, revoca **todos** los demás dispositivos y borra los códigos de vínculo abiertos:
/// quien conocía la contraseña anterior pudo entrar o vincular otro dispositivo. Devuelve los revocados.
pub async fn change_password(
    pool: &PgPool,
    bus: &EventBus,
    device: &AuthenticatedDevice,
    input: PasswordChangeInput,
) -> Result<Vec<DeviceId>, ApiError> {
    let scope = device.scope;
    let user_id = verify_current_password(pool, device, input.current).await?;
    let new_hash = hash_password(input.new).await?;
    let mut tx = db::begin(pool).await?;
    let mut pending = PendingEvents::lock(&mut tx, &scope).await?;
    users::update_password(&mut tx, &scope, user_id, &new_hash).await?;
    let revoked = devices::revoke_all_except(&mut tx, &scope, Some(device.device_id)).await?;
    link_codes::delete_open(&mut tx, &scope).await?;
    announce_revoked(&mut tx, &mut pending, &scope, &revoked).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(revoked)
}

async fn verify_current_password(
    pool: &PgPool,
    device: &AuthenticatedDevice,
    current: String,
) -> Result<UserId, ApiError> {
    let mut conn = pool.acquire().await?;
    let user_id = match device.user_id {
        Some(user_id) => Some(user_id),
        None => users::find_owner(&mut conn, &device.scope).await?,
    };
    let user_id = user_id.ok_or_else(|| ApiError::NotFound("El negocio no tiene dueño".into()))?;
    let stored = users::find_password_hash(&mut conn, &device.scope, user_id).await?;
    drop(conn);
    if verify_password(current, stored).await? {
        return Ok(user_id);
    }
    let message = "La contraseña actual no es correcta";
    Err(ApiError::BadRequest {
        message: message.into(),
        details: Some(ErrorDetails::from([("current".to_owned(), message.to_owned())])),
    })
}
