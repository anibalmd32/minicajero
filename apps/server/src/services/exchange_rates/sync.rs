//! Sincronización global con DolarAPI: una consulta compartida aunque la pidan varios a la vez, un bloqueo
//! consultivo entre instancias y un `rate.changed` por negocio en `auto` cuando cambia la tasa oficial.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sqlx::PgPool;
use time::OffsetDateTime;
use tokio::sync::Mutex;

use super::dolar_api::{OfficialRate, OfficialRateSource};
use super::overview::rate_body;
use crate::db::{self, Tx};
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::repositories::{exchange_rates, manual_rates};
use crate::scope::{BusinessId, BusinessScope};

const SAVE_FAILED_MESSAGE: &str = "No se pudo guardar la tasa obtenida de la API";

/// Sincronizador compartido por todo el servidor.
pub struct RateSyncer {
    source: Arc<dyn OfficialRateSource>,
    gate: Mutex<()>,
    syncing: AtomicBool,
}

impl RateSyncer {
    pub fn new(source: Arc<dyn OfficialRateSource>) -> Self {
        Self {
            source,
            gate: Mutex::new(()),
            syncing: AtomicBool::new(false),
        }
    }

    /// ¿Hay una sincronización en curso en este servidor?
    pub fn is_syncing(&self) -> bool {
        self.syncing.load(Ordering::SeqCst)
    }

    /// Consulta la tasa oficial y la registra. Si ya hay una sincronización en curso, espera a que termine en
    /// vez de lanzar otra. Los fallos de la API quedan en el estado (`last_error`), no son errores.
    pub async fn sync(&self, pool: &PgPool, bus: &EventBus) -> Result<(), ApiError> {
        let Ok(_running) = self.gate.try_lock() else {
            drop(self.gate.lock().await);
            return Ok(());
        };
        self.syncing.store(true, Ordering::SeqCst);
        let result = run_sync(pool, bus, self.source.as_ref()).await;
        self.syncing.store(false, Ordering::SeqCst);
        result
    }
}

async fn run_sync(pool: &PgPool, bus: &EventBus, source: &dyn OfficialRateSource) -> Result<(), ApiError> {
    let attempt_at = OffsetDateTime::now_utc();
    let mut tx = db::begin(pool).await?;
    if !exchange_rates::try_lock_sync(&mut tx).await? {
        return Ok(());
    }
    let official = match source.fetch_official().await {
        Ok(official) => official,
        Err(error) => {
            tracing::warn!(error = %error, "sincronización de la tasa fallida");
            exchange_rates::record_attempt(&mut tx, attempt_at, Some(&error.0)).await?;
            return db::commit(tx).await;
        }
    };
    match save_official(tx, official, attempt_at).await {
        Ok(true) => announce_to_auto_businesses(pool, bus).await,
        Ok(false) => Ok(()),
        Err(error) => {
            tracing::error!(error = %error, "no se pudo guardar la tasa oficial");
            let mut tx = db::begin(pool).await?;
            exchange_rates::record_attempt(&mut tx, attempt_at, Some(SAVE_FAILED_MESSAGE)).await?;
            db::commit(tx).await
        }
    }
}

/// Registra la tasa: si el valor y la fecha de la API no cambiaron solo anota la comprobación.
/// Devuelve `true` si es una tasa nueva.
async fn save_official(mut tx: Tx, official: OfficialRate, attempt_at: OffsetDateTime) -> Result<bool, ApiError> {
    let rate_scaled = official.rate.scaled();
    let latest = exchange_rates::latest(&mut tx).await?;
    let same = latest
        .as_ref()
        .filter(|latest| latest.rate_scaled == rate_scaled && latest.api_date == Some(official.api_date));
    match same {
        Some(latest) => exchange_rates::touch(&mut tx, latest.id).await?,
        None => exchange_rates::insert(&mut tx, rate_scaled, official.api_date).await?,
    }
    exchange_rates::record_attempt(&mut tx, attempt_at, None).await?;
    db::commit(tx).await?;
    Ok(same.is_none())
}

/// `rate.changed` para cada negocio en `auto`, cada uno en su propia transacción.
async fn announce_to_auto_businesses(pool: &PgPool, bus: &EventBus) -> Result<(), ApiError> {
    let businesses = manual_rates::auto_businesses(&mut *pool.acquire().await?).await?;
    for business in businesses {
        if let Err(error) = announce(pool, bus, business).await {
            tracing::warn!(business = %business, error = %error, "no se pudo anunciar la tasa nueva");
        }
    }
    Ok(())
}

async fn announce(pool: &PgPool, bus: &EventBus, business: BusinessId) -> Result<(), ApiError> {
    let scope = BusinessScope::system(business);
    let mut tx = db::begin(pool).await?;
    let mut pending = PendingEvents::lock(&mut tx, &scope).await?;
    let body = rate_body(&mut tx, &scope).await?;
    pending.record(&mut tx, &scope, Event::RateChanged(body)).await?;
    pending.commit_and_publish(tx, bus).await
}
