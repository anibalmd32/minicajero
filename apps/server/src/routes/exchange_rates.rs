use std::sync::Arc;

use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{get, post, put};
use sqlx::PgPool;

use crate::dto::exchange_rates::{ExchangeRateOverview, RateHistoryPage};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::security::rate_limits::RateLimits;
use crate::services::exchange_rates::{
    RateContext, RateSyncer, get_overview, history, parse_manual_rate, parse_mode, refresh, set_manual_rate, set_mode,
};
use crate::services::pagination::parse_pagination;

fn context<'a>(pool: &'a PgPool, bus: &'a EventBus, syncer: &'a RateSyncer) -> RateContext<'a> {
    RateContext { pool, bus, syncer }
}

#[get("/exchange-rate")]
pub async fn get(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    syncer: &State<Arc<RateSyncer>>,
    session: DeviceSession,
) -> Result<Json<ExchangeRateOverview>, ApiError> {
    Ok(Json(get_overview(&context(pool, bus, syncer), session.scope()).await?))
}

#[get("/exchange-rate/history?<limit>&<offset>")]
pub async fn get_history(
    pool: &State<PgPool>,
    session: DeviceSession,
    limit: Option<&str>,
    offset: Option<&str>,
) -> Result<Json<RateHistoryPage>, ApiError> {
    let page = parse_pagination(limit, offset)?;
    Ok(Json(history(pool, session.scope(), page).await?))
}

#[post("/exchange-rate/refresh")]
pub async fn post_refresh(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    syncer: &State<Arc<RateSyncer>>,
    limits: &State<RateLimits>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&Value::Null);
    let limiter = &limits.rate_refresh_by_business;
    refresh(&context(pool, bus, syncer), session.scope(), limiter, key.as_ref()).await
}

#[put("/exchange-rate/manual", data = "<body>")]
pub async fn put_manual(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    syncer: &State<Arc<RateSyncer>>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let rate = parse_manual_rate(&body)?;
    let key = idempotency.request(&body);
    set_manual_rate(&context(pool, bus, syncer), session.scope(), rate, key.as_ref()).await
}

#[put("/exchange-rate/mode", data = "<body>")]
pub async fn put_mode(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    syncer: &State<Arc<RateSyncer>>,
    limits: &State<RateLimits>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let mode = parse_mode(&body)?;
    let key = idempotency.request(&body);
    let limiter = &limits.rate_mode_sync_by_business;
    set_mode(
        &context(pool, bus, syncer),
        session.scope(),
        mode,
        limiter,
        key.as_ref(),
    )
    .await
}
