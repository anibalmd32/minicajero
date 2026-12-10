//! Libro de eventos por negocio (ADR-0014): se escribe en la transacción del cambio y se difunde tras el `COMMIT`.
//!
//! Uso en un servicio, justo después de abrir la transacción y antes de tocar filas de datos:
//! `let mut pending = PendingEvents::lock(&mut tx, &scope).await?;` (bloquea el contador del negocio)
//! `pending.record(&mut tx, &scope, event).await?;` (una o varias veces)
//! `pending.commit_and_publish(tx, &bus).await?;`
//! Si la transacción se revierte, no queda evento ni se difunde nada.

mod bus;
mod messages;
mod types;

use sqlx::PgConnection;
use time::OffsetDateTime;

pub use bus::EventBus;
pub use messages::{ClientMessage, ServerMessage, close_codes};
pub use types::{DeviceLinkedPayload, DeviceRevokedPayload, Event};

use crate::db::{self, Tx};
use crate::errors::ApiError;
use crate::repositories::{business_events, counters};
use crate::scope::{BusinessId, BusinessScope};

/// Evento escrito en el libro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedEvent {
    pub business_id: BusinessId,
    pub seq: i64,
    pub event: Event,
    pub created_at: OffsetDateTime,
}

impl RecordedEvent {
    /// Mensaje para el WebSocket.
    pub fn to_message(&self) -> ServerMessage {
        ServerMessage::Event {
            seq: self.seq,
            event: self.event.clone(),
            created_at: self.created_at,
        }
    }
}

/// Toma el siguiente `seq` (bloqueo de fila de `business_counters`) e inserta el evento en la transacción.
pub async fn record(conn: &mut PgConnection, scope: &BusinessScope, event: Event) -> Result<RecordedEvent, ApiError> {
    let seq = counters::next_event_seq(conn, scope).await?;
    let created_at = business_events::insert(conn, scope, seq, &event).await?;
    Ok(RecordedEvent {
        business_id: scope.business_id(),
        seq,
        event,
        created_at,
    })
}

/// Eventos escritos en una transacción, pendientes de difundir.
#[derive(Debug)]
pub struct PendingEvents(Vec<RecordedEvent>);

impl PendingEvents {
    /// Bloquea la fila de contadores del negocio (orden de bloqueos: contador primero, luego filas de datos en
    /// orden de `id`) y prepara la lista de eventos de la transacción.
    pub async fn lock(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Self, ApiError> {
        if !counters::lock(conn, scope).await? {
            return Err(ApiError::NotFound("El negocio no existe".into()));
        }
        Ok(Self(Vec::new()))
    }

    /// Escribe un evento en la transacción y lo guarda para difundirlo tras el `COMMIT`.
    pub async fn record(
        &mut self,
        conn: &mut PgConnection,
        scope: &BusinessScope,
        event: Event,
    ) -> Result<(), ApiError> {
        self.0.push(record(conn, scope, event).await?);
        Ok(())
    }

    /// Confirma la transacción y solo entonces difunde los eventos.
    pub async fn commit_and_publish(self, tx: Tx, bus: &EventBus) -> Result<(), ApiError> {
        db::commit(tx).await?;
        bus.publish(self.0);
        Ok(())
    }
}
