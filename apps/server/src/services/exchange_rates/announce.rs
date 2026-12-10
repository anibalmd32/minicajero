//! Aviso `rate.changed` a los negocios en `auto` cuando cambia la tasa oficial, cada uno en su transacción.
//! Se recuerda qué tasa se anunció (`rate_sync_status.announced_rate_id`): si el aviso falla a mitad o el
//! proceso muere, la siguiente sincronización lo repite en vez de darlo por hecho.

use sqlx::PgPool;
use tokio::sync::Mutex;

use super::overview::rate_body;
use crate::db;
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::repositories::{exchange_rates, manual_rates};
use crate::scope::{BusinessId, BusinessScope};

const MAX_PASSES: usize = 3;

enum Pass {
    UpToDate,
    Announced,
    Incomplete,
}

/// Anuncia la última tasa oficial si aún no se anunció. Si ya hay un anuncio en curso no hace nada: ese anuncio
/// vuelve a comprobar al terminar, por si llegó otra tasa mientras tanto.
pub async fn announce_pending(pool: &PgPool, bus: &EventBus, gate: &Mutex<()>) {
    let Ok(_running) = gate.try_lock() else {
        return;
    };
    for _ in 0..MAX_PASSES {
        match announce_latest(pool, bus).await {
            Ok(Pass::Announced) => {}
            Ok(Pass::UpToDate | Pass::Incomplete) => return,
            Err(error) => {
                tracing::warn!(error = %error, "no se pudo anunciar la tasa oficial; se reintentará");
                return;
            }
        }
    }
}

async fn announce_latest(pool: &PgPool, bus: &EventBus) -> Result<Pass, ApiError> {
    let mut conn = pool.acquire().await?;
    let Some(latest) = exchange_rates::latest(&mut conn).await? else {
        return Ok(Pass::UpToDate);
    };
    if exchange_rates::announced_rate_id(&mut conn).await? == Some(latest.id) {
        return Ok(Pass::UpToDate);
    }
    let businesses = manual_rates::auto_businesses(&mut conn).await?;
    drop(conn);
    let mut failed = 0_usize;
    for business in businesses {
        if let Err(error) = announce(pool, bus, business).await {
            tracing::warn!(business = %business, error = %error, "no se pudo anunciar la tasa nueva");
            failed += 1;
        }
    }
    if failed > 0 {
        return Ok(Pass::Incomplete);
    }
    exchange_rates::set_announced(&mut *pool.acquire().await?, latest.id).await?;
    Ok(Pass::Announced)
}

async fn announce(pool: &PgPool, bus: &EventBus, business: BusinessId) -> Result<(), ApiError> {
    let scope = BusinessScope::system(business);
    let mut tx = db::begin(pool).await?;
    let mut pending = PendingEvents::lock(&mut tx, &scope).await?;
    let body = rate_body(&mut tx, &scope).await?;
    pending.record(&mut tx, &scope, Event::RateChanged(body)).await?;
    pending.commit_and_publish(tx, bus).await
}
