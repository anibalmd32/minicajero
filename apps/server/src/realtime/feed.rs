//! Entrega ordenada de eventos: primero los pendientes desde el cursor y luego los en vivo, sin huecos ni duplicados.

use std::sync::Arc;

use sqlx::PgPool;
use tokio::sync::broadcast::{self, error::RecvError};

use crate::errors::ApiError;
use crate::events::{EventBus, RecordedEvent};
use crate::repositories::business_events;
use crate::scope::BusinessScope;

/// Lo que se entrega al dispositivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedItem {
    Ready(i64),
    Event(RecordedEvent),
    Resync(i64),
}

/// Lo que sale del canal en vivo, antes de compararlo con el cursor.
#[derive(Debug, Clone)]
pub enum Signal {
    Event(Arc<RecordedEvent>),
    Lagged,
    Closed,
}

/// Flujo de eventos de un negocio para una conexión.
pub struct Feed {
    pool: PgPool,
    scope: BusinessScope,
    receiver: broadcast::Receiver<Arc<RecordedEvent>>,
    last_sent: i64,
}

fn needs_resync(since: i64, current: i64, oldest: Option<i64>) -> bool {
    let first_available = oldest.unwrap_or(current + 1);
    since < 0 || since > current || since + 1 < first_available
}

impl Feed {
    /// Se suscribe **antes** de leer la base: un evento confirmado mientras tanto llega por los dos caminos
    /// y el duplicado se descarta por `seq`.
    pub async fn open(
        pool: &PgPool,
        bus: &EventBus,
        scope: BusinessScope,
        since: Option<i64>,
    ) -> Result<(Self, Vec<FeedItem>), ApiError> {
        let receiver = bus.subscribe(scope.business_id());
        let mut conn = pool.acquire().await?;
        let (current, oldest) = business_events::bounds(&mut conn, &scope).await?;
        let mut items = vec![FeedItem::Ready(current)];
        match since {
            None => {}
            Some(since) if needs_resync(since, current, oldest) => items.push(FeedItem::Resync(current)),
            Some(since) => {
                let pending = business_events::list_between(&mut conn, &scope, since, current).await?;
                items.extend(pending.into_iter().map(FeedItem::Event));
            }
        }
        let feed = Self {
            pool: pool.clone(),
            scope,
            receiver,
            last_sent: current,
        };
        Ok((feed, items))
    }

    /// Espera la siguiente señal del canal. Cancelar esta espera (por ejemplo dentro de `select!`) no pierde
    /// nada: solo lee del canal, sin tocar la base ni el cursor.
    pub async fn signal(&mut self) -> Signal {
        match self.receiver.recv().await {
            Ok(event) => Signal::Event(event),
            Err(RecvError::Lagged(_)) => Signal::Lagged,
            Err(RecvError::Closed) => Signal::Closed,
        }
    }

    /// Convierte una señal en lo que hay que entregar. Si el evento llega con hueco (otra transacción publicó
    /// antes) o el canal se atrasó, completa desde la base. Vacío si el evento ya se había entregado.
    /// No debe cancelarse a medias: la señal ya salió del canal.
    pub async fn resolve(&mut self, signal: Signal) -> Result<Vec<FeedItem>, ApiError> {
        match signal {
            Signal::Event(event) if event.seq <= self.last_sent => Ok(Vec::new()),
            Signal::Event(event) if event.seq == self.last_sent + 1 => {
                self.last_sent = event.seq;
                Ok(vec![FeedItem::Event(event.as_ref().clone())])
            }
            Signal::Event(event) => self.catch_up(event.seq).await,
            Signal::Lagged => {
                let mut conn = self.pool.acquire().await?;
                let (current, _) = business_events::bounds(&mut conn, &self.scope).await?;
                drop(conn);
                self.catch_up(current).await
            }
            Signal::Closed => Err(ApiError::Internal("canal de eventos cerrado".into())),
        }
    }

    /// Espera la siguiente señal y la resuelve. No usar dentro de `select!`: ahí van `signal` y `resolve`.
    pub async fn next(&mut self) -> Result<Vec<FeedItem>, ApiError> {
        let signal = self.signal().await;
        self.resolve(signal).await
    }

    async fn catch_up(&mut self, until: i64) -> Result<Vec<FeedItem>, ApiError> {
        let mut conn = self.pool.acquire().await?;
        let events = business_events::list_between(&mut conn, &self.scope, self.last_sent, until).await?;
        let contiguous = events.first().is_none_or(|first| first.seq == self.last_sent + 1);
        self.last_sent = self.last_sent.max(until);
        if !contiguous {
            return Ok(vec![FeedItem::Resync(self.last_sent)]);
        }
        Ok(events.into_iter().map(FeedItem::Event).collect())
    }
}
