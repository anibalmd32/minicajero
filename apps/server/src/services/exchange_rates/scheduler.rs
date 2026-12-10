//! Sincronización periódica de la tasa oficial: al arrancar y cada 3 horas. No corre con `MC_ENV=test`.

use std::sync::Arc;
use std::time::Duration;

use rocket::tokio;
use sqlx::PgPool;

use super::RateSyncer;
use crate::events::EventBus;

/// Intervalo de sincronización automática.
pub const RATE_SYNC_INTERVAL: Duration = Duration::from_secs(3 * 60 * 60);

/// Lanza la sincronización en segundo plano: la primera de inmediato y luego cada `RATE_SYNC_INTERVAL`.
pub fn spawn_rate_sync(pool: PgPool, bus: EventBus, syncer: Arc<RateSyncer>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(RATE_SYNC_INTERVAL);
        loop {
            interval.tick().await;
            if let Err(error) = syncer.sync(&pool, &bus).await {
                tracing::warn!(error = ?error, "la sincronización periódica de la tasa falló");
            }
        }
    });
}
