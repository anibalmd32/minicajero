//! Límites de intentos fallidos de los endpoints públicos, compartidos por todo el servidor.

use std::time::Duration;

use super::attempt_limiter::AttemptLimiter;

const LINK_FAILURES_PER_IP: usize = 5;
const LINK_WINDOW: Duration = Duration::from_secs(10 * 60);

/// Límites en memoria. Con varias instancias del servidor cada una lleva su cuenta.
pub struct RateLimits {
    /// Fallos de `POST /auth/link` por IP.
    pub link_by_ip: AttemptLimiter,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            link_by_ip: AttemptLimiter::new(LINK_FAILURES_PER_IP, LINK_WINDOW),
        }
    }
}
