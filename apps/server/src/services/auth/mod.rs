//! Entrar con correo y contraseña, salir y cambiar la contraseña.

mod input;

use sqlx::PgPool;

pub use input::{LoginInput, PasswordChangeInput, parse_login, parse_password_change};

use crate::db;
use crate::dto::session::{SessionBody, SessionCreatedBody};
use crate::errors::{ApiError, ErrorDetails};
use crate::models::DeviceOrigin;
use crate::repositories::{devices, users};
use crate::scope::{BusinessScope, DeviceId, UserId};
use crate::security::password::{hash_password, verify_password};
use crate::services::device_sessions::{AuthenticatedDevice, DeviceRequest, issue_device_session};
use crate::services::session_view::{load_session, session_created};

const WRONG_CREDENTIALS: &str = "Correo o contraseña incorrectos";

/// Comprueba la contraseña (en tiempo constante aunque el correo no exista) y crea un dispositivo.
pub async fn login(pool: &PgPool, input: LoginInput) -> Result<SessionCreatedBody, ApiError> {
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
    let session = issue_device_session(&mut tx, &scope, &request).await?;
    let body = session_created(&mut tx, &scope.with_device(session.device_id), session.token).await?;
    db::commit(tx).await?;
    Ok(body)
}

/// Sesión del dispositivo actual.
pub async fn current_session(pool: &PgPool, device: &AuthenticatedDevice) -> Result<SessionBody, ApiError> {
    let mut conn = pool.acquire().await?;
    load_session(&mut conn, &device.scope).await
}

/// Revoca el dispositivo actual.
pub async fn logout(pool: &PgPool, device: &AuthenticatedDevice) -> Result<DeviceId, ApiError> {
    let mut tx = db::begin(pool).await?;
    devices::revoke(&mut tx, &device.scope, device.device_id).await?;
    db::commit(tx).await?;
    Ok(device.device_id)
}

/// Cambia la contraseña del dueño y revoca los demás dispositivos creados al entrar con correo.
/// Devuelve los dispositivos revocados.
pub async fn change_password(
    pool: &PgPool,
    device: &AuthenticatedDevice,
    input: PasswordChangeInput,
) -> Result<Vec<DeviceId>, ApiError> {
    let scope = device.scope;
    let user_id = verify_current_password(pool, device, input.current).await?;
    let new_hash = hash_password(input.new).await?;
    let mut tx = db::begin(pool).await?;
    users::update_password(&mut tx, &scope, user_id, &new_hash).await?;
    let revoked = devices::revoke_logins_except(&mut tx, &scope, device.device_id).await?;
    db::commit(tx).await?;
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
