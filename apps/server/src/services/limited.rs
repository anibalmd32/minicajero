//! Activar, entrar y cambiar la contraseña con límite de intentos fallidos. El intento se reserva antes de
//! verificar y se devuelve si no era un fallo de credenciales: una ráfaga simultánea no supera el límite.

use sqlx::PgPool;

use crate::dto::session::SessionCreatedBody;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::scope::DeviceId;
use crate::security::rate_limits::{RateLimits, release_attempts, reserve_attempts};
use crate::services::activation::{ActivateInput, activate};
use crate::services::auth::{LoginInput, PasswordChangeInput, change_password, login};
use crate::services::device_sessions::AuthenticatedDevice;

fn is_invalid_key(error: &ApiError) -> bool {
    matches!(error, ApiError::Conflict { details: Some(details), .. } if details.contains_key("key"))
}

fn is_wrong_current_password(error: &ApiError) -> bool {
    matches!(error, ApiError::BadRequest { details: Some(details), .. } if details.contains_key("current"))
}

/// Entra con correo y contraseña. 5 fallos por cuenta o 20 por IP en 15 minutos responden 429.
pub async fn login_limited(
    pool: &PgPool,
    bus: &EventBus,
    limits: &RateLimits,
    client_ip: &str,
    input: LoginInput,
) -> Result<SessionCreatedBody, ApiError> {
    let account = input.email.clone();
    let checks = [
        (&limits.login_by_ip, client_ip),
        (&limits.login_by_account, account.as_str()),
    ];
    reserve_attempts(&checks)?;
    let result = login(pool, bus, input).await;
    match &result {
        Err(ApiError::Unauthorized(_)) => {}
        Ok(_) => {
            limits.login_by_ip.release(client_ip);
            limits.login_by_account.clear(&account);
        }
        Err(_) => release_attempts(&checks),
    }
    result
}

/// Activa una cuenta. 10 claves inválidas por IP en 15 minutos responden 429.
pub async fn activate_limited(
    pool: &PgPool,
    bus: &EventBus,
    limits: &RateLimits,
    client_ip: &str,
    input: ActivateInput,
) -> Result<SessionCreatedBody, ApiError> {
    let checks = [(&limits.activate_by_ip, client_ip)];
    reserve_attempts(&checks)?;
    let result = activate(pool, bus, input).await;
    if !result.as_ref().err().is_some_and(is_invalid_key) {
        release_attempts(&checks);
    }
    result
}

/// Cambia la contraseña. 5 contraseñas actuales incorrectas por negocio en 15 minutos responden 429.
pub async fn change_password_limited(
    pool: &PgPool,
    bus: &EventBus,
    limits: &RateLimits,
    device: &AuthenticatedDevice,
    input: PasswordChangeInput,
) -> Result<Vec<DeviceId>, ApiError> {
    let key = device.scope.business_id().to_string();
    let checks = [(&limits.password_by_business, key.as_str())];
    reserve_attempts(&checks)?;
    let result = change_password(pool, bus, device, input).await;
    match &result {
        Err(error) if is_wrong_current_password(error) => {}
        Ok(_) => limits.password_by_business.clear(&key),
        Err(_) => release_attempts(&checks),
    }
    result
}
