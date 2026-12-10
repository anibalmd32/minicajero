//! Sincronización periódica de la tasa oficial: al arrancar y cada 3 horas; tras un fallo, a los 5 minutos.
//! Un pánico en una iteración no termina la tarea. No corre con `MC_ENV=test`.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;

use rocket::futures::FutureExt;
use rocket::tokio;
use sqlx::PgPool;

use super::RateSyncer;
use crate::events::EventBus;
use crate::repositories::exchange_rates;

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

async fn last_sync_succeeded(pool: &PgPool) -> bool {
    let Ok(mut conn) = pool.acquire().await else {
        return false;
    };
    exchange_rates::sync_status(&mut conn)
        .await
        .is_ok_and(|status| status.last_error.is_none())
}

async fn sync_once(pool: &PgPool, bus: &EventBus, syncer: &RateSyncer) -> bool {
    if let Err(error) = syncer.sync(pool, bus).await {
        tracing::warn!(error = ?error, "la sincronización periódica de la tasa falló");
        return false;
    }
    last_sync_succeeded(pool).await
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
