//! Sincronización periódica de la tasa oficial: al arrancar y cada 3 horas. Si la API no respondió o la tasa no
//! se pudo guardar, reintenta a los 5 minutos; una tasa rechazada espera al ciclo normal.
//! Un pánico en una iteración no termina la tarea. No corre con `MC_ENV=test`.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;

use rocket::futures::FutureExt;
use rocket::tokio;
use sqlx::PgPool;

use super::RateSyncer;
use crate::events::EventBus;

/// Intervalo de sincronización automática.
pub const RATE_SYNC_INTERVAL: Duration = Duration::from_secs(3 * 60 * 60);

/// Espera antes de reintentar tras una sincronización fallida.
pub const RATE_RETRY_INTERVAL: Duration = Duration::from_secs(5 * 60);

/// Espera hasta la siguiente sincronización según cómo terminó la anterior.
pub fn next_sync_delay(succeeded: bool) -> Duration {
    if succeeded {
        RATE_SYNC_INTERVAL
    } else {
        RATE_RETRY_INTERVAL
    }
}

async fn sync_once(pool: &PgPool, bus: &EventBus, syncer: &RateSyncer) -> bool {
    if let Err(error) = syncer.sync(pool, bus).await {
        tracing::warn!(error = ?error, "la sincronización periódica de la tasa falló");
        return false;
    }
    !syncer.should_retry_soon()
}

/// Lanza la sincronización en segundo plano: la primera de inmediato y luego según `next_sync_delay`.
pub fn spawn_rate_sync(pool: PgPool, bus: EventBus, syncer: Arc<RateSyncer>) {
    tokio::spawn(async move {
        loop {
            let attempt = AssertUnwindSafe(sync_once(&pool, &bus, &syncer)).catch_unwind().await;
            let succeeded = attempt.unwrap_or_else(|_| {
                tracing::error!("la sincronización periódica de la tasa terminó con un pánico");
                false
            });
            tokio::time::sleep(next_sync_delay(succeeded)).await;
        }
    });
}
