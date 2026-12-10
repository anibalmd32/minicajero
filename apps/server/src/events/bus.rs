//! Difusión en memoria de los eventos confirmados: un canal `broadcast` por negocio.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;

use super::RecordedEvent;
use crate::scope::BusinessId;

const CHANNEL_CAPACITY: usize = 256;

type Channels = HashMap<BusinessId, broadcast::Sender<Arc<RecordedEvent>>>;

/// Canales por negocio. Un dispositivo solo se suscribe al de su negocio.
#[derive(Clone, Default)]
pub struct EventBus {
    channels: Arc<Mutex<Channels>>,
}

impl EventBus {
    fn channels(&self) -> std::sync::MutexGuard<'_, Channels> {
        self.channels.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Recibe los eventos del negocio publicados desde ahora.
    pub fn subscribe(&self, business_id: BusinessId) -> broadcast::Receiver<Arc<RecordedEvent>> {
        let mut channels = self.channels();
        let sender = channels
            .entry(business_id)
            .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0);
        sender.subscribe()
    }

    /// Publica eventos ya confirmados. Solo se llama después del `COMMIT`.
    pub fn publish(&self, events: Vec<RecordedEvent>) {
        let mut channels = self.channels();
        for event in events {
            let business_id = event.business_id;
            let Some(sender) = channels.get(&business_id) else {
                continue;
            };
            if sender.send(Arc::new(event)).is_err() {
                channels.remove(&business_id);
            }
        }
    }

    /// Quita los canales sin suscriptores.
    pub fn prune(&self) -> usize {
        let mut channels = self.channels();
        let before = channels.len();
        channels.retain(|_, sender| sender.receiver_count() > 0);
        before - channels.len()
    }

    /// Canales abiertos.
    pub fn channel_count(&self) -> usize {
        self.channels().len()
    }
}
