//! Tasa vigente de un negocio: la del origen preferido por su modo y, si no existe, la del otro.

use minicajero_domain::Rate;
use sqlx::PgConnection;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::RateSyncer;
use crate::dto::exchange_rates::{ExchangeRateOverview, RateBody, RateSyncStatusBody};
use crate::dto::numbers::RateValue;
use crate::errors::ApiError;
use crate::models::{RateMode, RateSource};
use crate::repositories::exchange_rates::{self, StoredRate, SyncStatusRow};
use crate::repositories::manual_rates;
use crate::scope::BusinessScope;

/// Antigüedad máxima de la última sincronización correcta antes de considerar la tasa desactualizada.
pub const STALE_AFTER: Duration = Duration::hours(6);

/// Tasa que deben usar ventas y abonos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentRate {
    pub id: Uuid,
    pub rate: Rate,
    pub source: RateSource,
}

async fn resolve(
    conn: &mut PgConnection,
    scope: &BusinessScope,
) -> Result<(RateMode, Option<(StoredRate, RateSource)>), ApiError> {
    let mode = RateMode::parse(&manual_rates::mode(conn, scope).await?).unwrap_or(RateMode::Auto);
    let api = exchange_rates::latest(conn).await?.map(|rate| (rate, RateSource::Api));
    let manual = manual_rates::latest(conn, scope)
        .await?
        .map(|rate| (rate, RateSource::Manual));
    let current = match mode {
        RateMode::Auto => api.or(manual),
        RateMode::Manual => manual.or(api),
    };
    Ok((mode, current))
}

/// Tasa vigente del negocio, o `None` si no hay ninguna. Se usa dentro de la transacción de ventas y abonos.
pub async fn current_rate(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Option<CurrentRate>, ApiError> {
    let (_, current) = resolve(conn, scope).await?;
    Ok(current.and_then(|(stored, source)| {
        let rate = Rate::from_scaled(stored.rate_scaled).ok()?;
        Some(CurrentRate {
            id: stored.id,
            rate,
            source,
        })
    }))
}

/// Tasa vigente en la forma de la API (también es el contenido de `rate.changed`).
pub async fn rate_body(conn: &mut PgConnection, scope: &BusinessScope) -> Result<RateBody, ApiError> {
    let (mode, current) = resolve(conn, scope).await?;
    let Some((stored, source)) = current else {
        return Ok(RateBody {
            id: None,
            rate: None,
            source: None,
            mode,
            api_date: None,
            updated_at: None,
        });
    };
    let updated_at = match source {
        RateSource::Api => stored.last_checked_at,
        RateSource::Manual => stored.created_at,
    };
    Ok(RateBody {
        id: Some(stored.id),
        rate: Rate::from_scaled(stored.rate_scaled).ok().map(RateValue),
        source: Some(source),
        mode,
        api_date: stored.api_date,
        updated_at: Some(updated_at),
    })
}

/// Estado de la sincronización en la forma de la API.
pub fn status_body(row: SyncStatusRow, syncing: bool, now: OffsetDateTime) -> RateSyncStatusBody {
    let stale = row.last_success_at.is_none_or(|success| now - success > STALE_AFTER);
    RateSyncStatusBody {
        online: row.last_attempt_at.is_some() && row.last_error.is_none(),
        syncing,
        stale,
        last_attempt_at: row.last_attempt_at,
        last_success_at: row.last_success_at,
        last_error: row.last_error,
    }
}

/// Tasa vigente y estado de sincronización.
pub async fn overview(
    conn: &mut PgConnection,
    syncer: &RateSyncer,
    scope: &BusinessScope,
) -> Result<ExchangeRateOverview, ApiError> {
    let current = rate_body(conn, scope).await?;
    let row = exchange_rates::sync_status(conn).await?;
    let status = status_body(row, syncer.is_syncing(), OffsetDateTime::now_utc());
    Ok(ExchangeRateOverview { current, status })
}
