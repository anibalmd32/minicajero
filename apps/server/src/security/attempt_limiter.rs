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

/// Al superar este número de claves se quitan las que ya no tienen intentos dentro de la ventana.
pub const PRUNE_ABOVE_KEYS: usize = 10_000;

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
        self.wait_seconds(&mut failures, key)
    }

    fn wait_seconds(&self, failures: &mut HashMap<String, Vec<Instant>>, key: &str) -> Option<u64> {
        if self.recent(failures, key) < self.limit {
            return None;
        }
        let oldest = failures.get(key).and_then(|attempts| attempts.first().copied())?;
        let elapsed = (self.clock)().saturating_duration_since(oldest);
        let remaining = self.window.saturating_sub(elapsed);
        Some((remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0)).max(1))
    }

    /// Anota un intento si queda cupo; si no, devuelve los segundos de espera. Comprobar y anotar es una sola
    /// operación: una ráfaga simultánea no puede superar el límite.
    pub fn try_reserve(&self, key: &str) -> Result<(), u64> {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(wait) = self.wait_seconds(&mut failures, key) {
            return Err(wait);
        }
        if failures.len() >= PRUNE_ABOVE_KEYS {
            self.prune(&mut failures);
        }
        failures.entry(key.to_owned()).or_default().push((self.clock)());
        Ok(())
    }

    fn prune(&self, failures: &mut HashMap<String, Vec<Instant>>) {
        let now = (self.clock)();
        failures.retain(|_, attempts| {
            attempts
                .iter()
                .any(|at| now.saturating_duration_since(*at) < self.window)
        });
    }

    /// Claves con intentos anotados (las vencidas se quitan al pasar de `PRUNE_ABOVE_KEYS`).
    pub fn tracked_keys(&self) -> usize {
        self.failures
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    /// Devuelve el último intento reservado: no fue un fallo.
    pub fn release(&self, key: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let emptied = failures.get_mut(key).is_some_and(|attempts| {
            attempts.pop();
            attempts.is_empty()
        });
        if emptied {
            failures.remove(key);
        }
    }

    /// Olvida los fallos de una clave (tras un acierto).
    pub fn clear(&self, key: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        failures.remove(key);
    }
}

#[cfg(test)]
mod tests;
