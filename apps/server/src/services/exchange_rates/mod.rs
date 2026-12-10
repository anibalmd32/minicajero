//! Tasa de cambio: una sincronización global con DolarAPI y, por negocio, el modo y la tasa manual.

mod announce;
pub mod dolar_api;
mod history;
mod input;
mod overview;
pub mod scheduler;
mod sync;
mod verdict;

use rocket::http::Status;
use sqlx::PgPool;

pub use history::history;
pub use input::{parse_manual_rate, parse_mode};
pub use overview::{CurrentRate, STALE_AFTER, current_rate, overview, rate_body};
pub use sync::RateSyncer;
pub use verdict::DEFAULT_MAX_JUMP_PERCENT;

use crate::db;
use crate::dto::exchange_rates::ExchangeRateOverview;
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::RateMode;
use crate::repositories::{exchange_rates, manual_rates};
use crate::scope::BusinessScope;
use crate::security::attempt_limiter::AttemptLimiter;

/// Dependencias de las operaciones de tasa.
pub struct RateContext<'a> {
    pub pool: &'a PgPool,
    pub bus: &'a EventBus,
    pub syncer: &'a RateSyncer,
}

/// `GET /exchange-rate`.
pub async fn get_overview(context: &RateContext<'_>, scope: &BusinessScope) -> Result<ExchangeRateOverview, ApiError> {
    overview(&mut *context.pool.acquire().await?, context.syncer, scope).await
}

/// Registra una tasa manual y pasa el negocio a `manual`.
pub async fn set_manual_rate(
    context: &RateContext<'_>,
    scope: &BusinessScope,
    rate_scaled: i64,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(context.pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    manual_rates::insert(&mut tx, scope, rate_scaled).await?;
    manual_rates::set_mode(&mut tx, scope, RateMode::Manual.as_str()).await?;
    let current = rate_body(&mut tx, scope).await?;
    pending.record(&mut tx, scope, Event::RateChanged(current)).await?;
    let body = overview(&mut tx, context.syncer, scope).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &body).await?;
    pending.commit_and_publish(tx, context.bus).await?;
    Ok(response)
}

fn no_manual_rate() -> ApiError {
    ApiError::Conflict {
        message: "No hay una tasa manual registrada. Fija una tasa manual primero.".into(),
        details: None,
    }
}

/// Cambia el modo. `manual` exige una tasa manual previa (409). Al volver a `auto` sin ninguna tasa oficial,
/// sincroniza antes de responder (como mucho 5 veces por minuto).
pub async fn set_mode(
    context: &RateContext<'_>,
    scope: &BusinessScope,
    mode: RateMode,
    limiter: &AttemptLimiter,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(context.pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    if mode == RateMode::Manual && manual_rates::latest(&mut tx, scope).await?.is_none() {
        return Err(no_manual_rate());
    }
    if manual_rates::set_mode(&mut tx, scope, mode.as_str()).await? {
        let current = rate_body(&mut tx, scope).await?;
        pending.record(&mut tx, scope, Event::RateChanged(current)).await?;
    }
    if mode == RateMode::Auto && exchange_rates::latest(&mut tx).await?.is_none() {
        pending.commit_and_publish(tx, context.bus).await?;
        return sync_then_finish(context, scope, limiter, key).await;
    }
    let body = overview(&mut tx, context.syncer, scope).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &body).await?;
    pending.commit_and_publish(tx, context.bus).await?;
    Ok(response)
}

async fn sync_then_finish(
    context: &RateContext<'_>,
    scope: &BusinessScope,
    limiter: &AttemptLimiter,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    if limiter.try_reserve(&scope.business_id().to_string()).is_ok() {
        context.syncer.sync(context.pool, context.bus).await?;
    }
    finish_with_overview(context, scope, key).await
}

/// Fuerza la sincronización (una vez por minuto por negocio) y devuelve el estado resultante.
pub async fn refresh(
    context: &RateContext<'_>,
    scope: &BusinessScope,
    limiter: &AttemptLimiter,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    if let Some(replayed) = idempotency::begin(&mut *db::begin(context.pool).await?, scope, key).await? {
        return Ok(replayed);
    }
    limiter
        .try_reserve(&scope.business_id().to_string())
        .map_err(|retry_after_seconds| ApiError::RateLimited { retry_after_seconds })?;
    context.syncer.sync(context.pool, context.bus).await?;
    finish_with_overview(context, scope, key).await
}

async fn finish_with_overview(
    context: &RateContext<'_>,
    scope: &BusinessScope,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(context.pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let body = overview(&mut tx, context.syncer, scope).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &body).await?;
    db::commit(tx).await?;
    Ok(response)
}
