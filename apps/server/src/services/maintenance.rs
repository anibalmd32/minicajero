//! Limpieza periódica: dispositivos sin uso en 90 días, códigos de vínculo caducados eventos de más de 7 días y respuestas idempotentes de más de 48 horas.

use std::time::Duration;

use rocket::tokio;
use sqlx::PgPool;

use crate::db;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::repositories::{business_events, devices, idempotency_keys, link_codes};

/// Cada cuánto corre la limpieza.
pub const CLEANUP_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// Resultado de una pasada de limpieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CleanupReport {
    pub revoked_devices: u64,
    pub deleted_link_codes: u64,
    pub deleted_events: u64,
    pub deleted_idempotency_keys: u64,
}

/// Una pasada de limpieza en una transacción.
pub async fn run_cleanup(pool: &PgPool) -> Result<CleanupReport, ApiError> {
    let mut tx = db::begin(pool).await?;
    let report = CleanupReport {
        revoked_devices: devices::revoke_stale(&mut tx).await?,
        deleted_link_codes: link_codes::delete_stale(&mut tx).await?,
        deleted_events: business_events::delete_expired(&mut tx).await?,
        deleted_idempotency_keys: idempotency_keys::delete_expired(&mut tx).await?,
    };
    db::commit(tx).await?;
    Ok(report)
}

/// Lanza la limpieza en segundo plano, una vez por `CLEANUP_INTERVAL`.
pub fn spawn_cleanup(pool: PgPool, bus: EventBus) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(CLEANUP_INTERVAL);
        loop {
            interval.tick().await;
            bus.prune();
            match run_cleanup(&pool).await {
                Ok(report) => tracing::info!(
                    revoked_devices = report.revoked_devices,
                    deleted_link_codes = report.deleted_link_codes,
                    deleted_events = report.deleted_events,
                    deleted_idempotency_keys = report.deleted_idempotency_keys,
                    "limpieza periódica"
                ),
                Err(error) => tracing::warn!(error = ?error, "la limpieza periódica falló"),
            }
        }
    });
}
