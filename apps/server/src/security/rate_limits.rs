//! Límites de intentos fallidos de los endpoints públicos, compartidos por todo el servidor.

use std::time::Duration;

use super::attempt_limiter::AttemptLimiter;
use crate::errors::ApiError;

const WINDOW: Duration = Duration::from_secs(15 * 60);
const LINK_WINDOW: Duration = Duration::from_secs(10 * 60);

/// Límites en memoria. Con varias instancias del servidor cada una lleva su cuenta.
pub struct RateLimits {
    /// 5 códigos de vínculo fallidos por IP en 10 minutos.
    pub link_by_ip: AttemptLimiter,
    /// 5 contraseñas fallidas por cuenta (correo) en 15 minutos.
    pub login_by_account: AttemptLimiter,
    /// 20 logins fallidos por IP en 15 minutos (protege contra probar muchas cuentas).
    pub login_by_ip: AttemptLimiter,
    /// 10 claves de activación fallidas por IP en 15 minutos.
    pub activate_by_ip: AttemptLimiter,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            link_by_ip: AttemptLimiter::new(5, LINK_WINDOW),
            login_by_account: AttemptLimiter::new(5, WINDOW),
            login_by_ip: AttemptLimiter::new(20, WINDOW),
            activate_by_ip: AttemptLimiter::new(10, WINDOW),
        }
    }
}

/// 429 con `Retry-After` si alguna de las claves está bloqueada en su limitador.
pub fn ensure_allowed(checks: &[(&AttemptLimiter, &str)]) -> Result<(), ApiError> {
    let wait = checks
        .iter()
        .filter_map(|(limiter, key)| limiter.retry_after(key))
        .max();
    match wait {
        Some(retry_after_seconds) => Err(ApiError::RateLimited { retry_after_seconds }),
        None => Ok(()),
    }
}

/// Anota un fallo en cada limitador.
pub fn record_failures(checks: &[(&AttemptLimiter, &str)]) {
    for (limiter, key) in checks {
        limiter.record_failure(key);
    }
}
