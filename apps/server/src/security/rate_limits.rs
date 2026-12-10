//! Límites de intentos fallidos de los endpoints públicos, compartidos por todo el servidor.

use std::time::Duration;

use super::attempt_limiter::AttemptLimiter;
use crate::errors::ApiError;

const WINDOW: Duration = Duration::from_secs(15 * 60);
const LINK_WINDOW: Duration = Duration::from_secs(10 * 60);
const RATE_REFRESH_WINDOW: Duration = Duration::from_secs(60);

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
    /// 5 contraseñas actuales fallidas por negocio en 15 minutos al cambiar la contraseña. No va por dispositivo:
    /// quien tiene una sesión puede crear y revocar dispositivos para reiniciar la cuenta.
    pub password_by_business: AttemptLimiter,
    /// Una actualización forzada de la tasa por negocio y minuto.
    pub rate_refresh_by_business: AttemptLimiter,
    /// 5 sincronizaciones por minuto y negocio al volver a `auto` sin tasa oficial.
    pub rate_mode_sync_by_business: AttemptLimiter,
    /// Una exportación de datos por negocio y minuto.
    pub export_by_business: AttemptLimiter,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            link_by_ip: AttemptLimiter::new(5, LINK_WINDOW),
            login_by_account: AttemptLimiter::new(5, WINDOW),
            login_by_ip: AttemptLimiter::new(20, WINDOW),
            activate_by_ip: AttemptLimiter::new(10, WINDOW),
            password_by_business: AttemptLimiter::new(5, WINDOW),
            rate_refresh_by_business: AttemptLimiter::new(1, RATE_REFRESH_WINDOW),
            rate_mode_sync_by_business: AttemptLimiter::new(5, RATE_REFRESH_WINDOW),
            export_by_business: AttemptLimiter::new(1, RATE_REFRESH_WINDOW),
        }
    }
}

/// Reserva un intento en cada limitador **antes** de comprobar nada costoso. Si alguno está agotado responde 429
/// con `Retry-After` y no deja ninguna reserva.
pub fn reserve_attempts(checks: &[(&AttemptLimiter, &str)]) -> Result<(), ApiError> {
    for (index, (limiter, key)) in checks.iter().enumerate() {
        if let Err(retry_after_seconds) = limiter.try_reserve(key) {
            release_attempts(&checks[..index]);
            return Err(ApiError::RateLimited { retry_after_seconds });
        }
    }
    Ok(())
}

/// Devuelve las reservas: el intento no fue un fallo de credenciales.
pub fn release_attempts(checks: &[(&AttemptLimiter, &str)]) {
    for (limiter, key) in checks {
        limiter.release(key);
    }
}
