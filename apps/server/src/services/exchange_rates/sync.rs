//! Sincronización global con DolarAPI: una consulta compartida aunque la pidan varios a la vez y un bloqueo
//! consultivo entre instancias. La API se consulta **antes** de abrir la transacción: ninguna conexión queda
//! ocupada mientras responde. El aviso a los negocios va después, fuera del candado de la consulta.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sqlx::PgPool;
use time::OffsetDateTime;
use tokio::sync::Mutex;

use super::announce::announce_pending;
use super::dolar_api::{OfficialRate, OfficialRateSource, RateApiError};
use super::verdict::{DEFAULT_MAX_JUMP_PERCENT, Verdict, judge, to_stored_precision};
use crate::db::{self, Tx};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::repositories::exchange_rates;

const SAVE_FAILED_MESSAGE: &str = "No se pudo guardar la tasa obtenida de la API";

/// Sincronizador compartido por todo el servidor.
pub struct RateSyncer {
    source: Arc<dyn OfficialRateSource>,
    max_jump_percent: u32,
    gate: Mutex<()>,
    announcing: Mutex<()>,
    syncing: AtomicBool,
    retry_soon: AtomicBool,
}

struct SyncingFlag<'a>(&'a AtomicBool);

impl<'a> SyncingFlag<'a> {
    fn raise(flag: &'a AtomicBool) -> Self {
        flag.store(true, Ordering::SeqCst);
        Self(flag)
    }
}

impl Drop for SyncingFlag<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl RateSyncer {
    pub fn new(source: Arc<dyn OfficialRateSource>) -> Self {
        Self {
            source,
            max_jump_percent: DEFAULT_MAX_JUMP_PERCENT,
            gate: Mutex::new(()),
            announcing: Mutex::new(()),
            syncing: AtomicBool::new(false),
            retry_soon: AtomicBool::new(false),
        }
    }

    /// Cambio máximo admitido entre dos tasas oficiales seguidas, en porcentaje. 0 desactiva la comprobación.
    pub fn with_max_jump_percent(mut self, percent: u32) -> Self {
        self.max_jump_percent = percent;
        self
    }

    /// ¿Conviene reintentar pronto? Sí si la API no respondió o la tasa no se pudo guardar. Una tasa rechazada
    /// (más antigua o con un salto excesivo) no: reintentar cada pocos minutos daría el mismo rechazo.
    pub fn should_retry_soon(&self) -> bool {
        self.retry_soon.load(Ordering::SeqCst)
    }

    /// ¿Hay una sincronización en curso en este servidor?
    pub fn is_syncing(&self) -> bool {
        self.syncing.load(Ordering::SeqCst)
    }

    /// Consulta la tasa oficial y la registra. Si ya hay una sincronización en curso, espera a que termine en
    /// vez de lanzar otra. Los fallos de la API y las tasas rechazadas quedan en el estado (`last_error`).
    pub async fn sync(&self, pool: &PgPool, bus: &EventBus) -> Result<(), ApiError> {
        let saved = {
            let Ok(_running) = self.gate.try_lock() else {
                drop(self.gate.lock().await);
                return Ok(());
            };
            let _flag = SyncingFlag::raise(&self.syncing);
            self.fetch_and_save(pool).await
        };
        announce_pending(pool, bus, &self.announcing).await;
        saved
    }

    async fn fetch_and_save(&self, pool: &PgPool) -> Result<(), ApiError> {
        let attempt_at = OffsetDateTime::now_utc();
        let fetched = self.source.fetch_official().await;
        self.retry_soon.store(fetched.is_err(), Ordering::SeqCst);
        match self.save(pool, fetched, attempt_at).await {
            Ok(()) => Ok(()),
            Err(error) => {
                self.retry_soon.store(true, Ordering::SeqCst);
                tracing::error!(error = %error, "no se pudo guardar la tasa oficial");
                let mut tx = db::begin(pool).await?;
                exchange_rates::record_attempt(&mut tx, attempt_at, Some(SAVE_FAILED_MESSAGE)).await?;
                db::commit(tx).await
            }
        }
    }

    async fn save(
        &self,
        pool: &PgPool,
        fetched: Result<OfficialRate, RateApiError>,
        attempt_at: OffsetDateTime,
    ) -> Result<(), ApiError> {
        let mut tx = db::begin(pool).await?;
        if !exchange_rates::try_lock_sync(&mut tx).await? {
            return Ok(());
        }
        let rejection = match fetched {
            Ok(official) => self.store(&mut tx, official).await?,
            Err(error) => Some(error.0),
        };
        if let Some(reason) = &rejection {
            tracing::warn!(reason = %reason, "la sincronización no cambió la tasa");
        }
        exchange_rates::record_attempt(&mut tx, attempt_at, rejection.as_deref()).await?;
        db::commit(tx).await
    }

    /// Registra la tasa si es nueva y creíble. Devuelve el motivo si se rechaza.
    async fn store(&self, tx: &mut Tx, official: OfficialRate) -> Result<Option<String>, ApiError> {
        let rate_scaled = official.rate.scaled();
        let api_date = to_stored_precision(official.api_date);
        let latest = exchange_rates::latest(tx).await?;
        let verdict = latest.as_ref().map_or(Verdict::New, |latest| {
            judge(latest, rate_scaled, api_date, self.max_jump_percent)
        });
        match (verdict, latest) {
            (Verdict::Same, Some(latest)) => exchange_rates::touch(tx, latest.id).await?,
            (Verdict::Rejected(reason), _) => return Ok(Some(reason)),
            _ => exchange_rates::insert(tx, rate_scaled, api_date).await?,
        }
        Ok(None)
    }
}
