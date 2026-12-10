//! Intentos fallidos por clave (IP o cuenta) en una ventana deslizante, en memoria.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Reloj inyectable para los tests.
pub type Clock = fn() -> Instant;

/// Cuenta fallos por clave; con `limit` fallos dentro de `window` la clave queda bloqueada.
pub struct AttemptLimiter {
    limit: usize,
    window: Duration,
    clock: Clock,
    failures: Mutex<HashMap<String, Vec<Instant>>>,
}

const MAX_TRACKED_KEYS: usize = 100_000;

impl AttemptLimiter {
    pub fn new(limit: usize, window: Duration) -> Self {
        Self::with_clock(limit, window, Instant::now)
    }

    pub fn with_clock(limit: usize, window: Duration, clock: Clock) -> Self {
        Self {
            limit,
            window,
            clock,
            failures: Mutex::new(HashMap::new()),
        }
    }

    fn recent(&self, failures: &mut HashMap<String, Vec<Instant>>, key: &str) -> usize {
        let now = (self.clock)();
        let Some(attempts) = failures.get_mut(key) else {
            return 0;
        };
        attempts.retain(|at| now.saturating_duration_since(*at) < self.window);
        let count = attempts.len();
        if count == 0 {
            failures.remove(key);
        }
        count
    }

    /// Segundos que faltan para que la clave se desbloquee, o `None` si no está bloqueada.
    pub fn retry_after(&self, key: &str) -> Option<u64> {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.recent(&mut failures, key) < self.limit {
            return None;
        }
        let oldest = failures.get(key).and_then(|attempts| attempts.first().copied())?;
        let elapsed = (self.clock)().saturating_duration_since(oldest);
        let remaining = self.window.saturating_sub(elapsed);
        Some((remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0)).max(1))
    }

    /// Registra un fallo.
    pub fn record_failure(&self, key: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        self.recent(&mut failures, key);
        if failures.len() >= MAX_TRACKED_KEYS {
            let now = (self.clock)();
            failures.retain(|_, attempts| {
                attempts
                    .iter()
                    .any(|at| now.saturating_duration_since(*at) < self.window)
            });
        }
        failures.entry(key.to_owned()).or_default().push((self.clock)());
    }

    /// Olvida los fallos de una clave (tras un acierto).
    pub fn clear(&self, key: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        failures.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloquea_al_llegar_al_limite_y_se_levanta_al_pasar_la_ventana() {
        let limiter = AttemptLimiter::new(3, Duration::from_millis(80));
        for _ in 0..2 {
            limiter.record_failure("10.0.0.1");
        }
        assert_eq!(limiter.retry_after("10.0.0.1"), None);
        limiter.record_failure("10.0.0.1");
        assert!(limiter.retry_after("10.0.0.1").is_some());
        assert_eq!(limiter.retry_after("10.0.0.2"), None);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(limiter.retry_after("10.0.0.1"), None);
    }

    #[test]
    fn un_acierto_limpia_los_fallos() {
        let limiter = AttemptLimiter::new(2, Duration::from_secs(60));
        limiter.record_failure("a");
        limiter.record_failure("a");
        assert_eq!(limiter.retry_after("a"), Some(60));
        limiter.clear("a");
        assert_eq!(limiter.retry_after("a"), None);
    }
}
