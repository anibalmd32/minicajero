//! Conexiones abiertas por dispositivo: como máximo 3.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::scope::DeviceId;

/// Máximo de WebSockets abiertos por dispositivo.
pub const MAX_CONNECTIONS_PER_DEVICE: usize = 3;

type Counts = Arc<Mutex<HashMap<DeviceId, usize>>>;

/// Máximo de WebSockets abiertos a la espera de `hello`, en todo el servidor.
pub const MAX_PENDING_HANDSHAKES: usize = 64;

/// Cuenta de conexiones por dispositivo y de conexiones sin identificar, compartida por el servidor.
#[derive(Clone, Default)]
pub struct ConnectionRegistry {
    counts: Counts,
    handshakes: Arc<AtomicUsize>,
}

/// Plaza de una conexión que aún no envió `hello`; al soltarla se libera.
pub struct HandshakeSlot {
    handshakes: Arc<AtomicUsize>,
}

impl Drop for HandshakeSlot {
    fn drop(&mut self) {
        self.handshakes.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Plaza ocupada por una conexión; al soltarla se libera.
pub struct ConnectionSlot {
    counts: Counts,
    device: DeviceId,
}

fn lock(counts: &Counts) -> std::sync::MutexGuard<'_, HashMap<DeviceId, usize>> {
    counts.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl ConnectionRegistry {
    /// Ocupa una plaza, o `None` si el dispositivo ya tiene el máximo.
    pub fn acquire(&self, device: DeviceId) -> Option<ConnectionSlot> {
        let mut counts = lock(&self.counts);
        let count = counts.entry(device).or_default();
        if *count >= MAX_CONNECTIONS_PER_DEVICE {
            return None;
        }
        *count += 1;
        Some(ConnectionSlot {
            counts: self.counts.clone(),
            device,
        })
    }

    /// Ocupa una plaza de espera de `hello`, o `None` si ya hay demasiadas conexiones sin identificar.
    pub fn acquire_handshake(&self) -> Option<HandshakeSlot> {
        self.handshakes
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |waiting| {
                (waiting < MAX_PENDING_HANDSHAKES).then_some(waiting + 1)
            })
            .ok()?;
        Some(HandshakeSlot {
            handshakes: self.handshakes.clone(),
        })
    }

    /// Conexiones abiertas de un dispositivo.
    pub fn count(&self, device: DeviceId) -> usize {
        lock(&self.counts).get(&device).copied().unwrap_or(0)
    }
}

impl Drop for ConnectionSlot {
    fn drop(&mut self) {
        let mut counts = lock(&self.counts);
        if let Some(count) = counts.get_mut(&self.device) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                counts.remove(&self.device);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admite_tres_conexiones_y_libera_al_cerrar() {
        let registry = ConnectionRegistry::default();
        let device = DeviceId::new();
        let slots: Vec<_> = (0..3).filter_map(|_| registry.acquire(device)).collect();
        assert_eq!(slots.len(), 3);
        assert!(registry.acquire(device).is_none());
        drop(slots);
        assert_eq!(registry.count(device), 0);
        assert!(registry.acquire(device).is_some());
    }

    #[test]
    fn limita_las_conexiones_sin_identificar_y_libera_al_soltar() {
        let registry = ConnectionRegistry::default();
        let waiting: Vec<_> = (0..MAX_PENDING_HANDSHAKES + 5)
            .filter_map(|_| registry.acquire_handshake())
            .collect();
        assert_eq!(waiting.len(), MAX_PENDING_HANDSHAKES);
        drop(waiting);
        assert!(registry.acquire_handshake().is_some());
    }
}
