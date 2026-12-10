//! Activar y entrar con límite de intentos fallidos (por IP y por cuenta).

use sqlx::PgPool;

use crate::dto::session::SessionCreatedBody;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::security::rate_limits::{RateLimits, ensure_allowed, record_failures};
use crate::services::activation::{ActivateInput, activate};
use crate::services::auth::{LoginInput, login};

fn is_invalid_key(error: &ApiError) -> bool {
    matches!(error, ApiError::Conflict { details: Some(details), .. } if details.contains_key("key"))
}

/// `POST /auth/login`: 5 fallos por correo o 20 por IP en 15 minutos → 429. Un acierto limpia los del correo.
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
    ensure_allowed(&checks)?;
    let result = login(pool, bus, input).await;
    match &result {
        Err(ApiError::Unauthorized(_)) => record_failures(&checks),
        Ok(_) => limits.login_by_account.clear(&account),
        Err(_) => {}
    }
    result
}

/// `POST /auth/activate`: 10 claves inválidas por IP en 15 minutos → 429.
pub async fn activate_limited(
    pool: &PgPool,
    bus: &EventBus,
    limits: &RateLimits,
    client_ip: &str,
    input: ActivateInput,
) -> Result<SessionCreatedBody, ApiError> {
    let checks = [(&limits.activate_by_ip, client_ip)];
    ensure_allowed(&checks)?;
    let result = activate(pool, bus, input).await;
    if result.as_ref().err().is_some_and(is_invalid_key) {
        record_failures(&checks);
    }
    result
}
