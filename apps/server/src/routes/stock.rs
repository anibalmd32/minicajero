use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{get, patch};
use sqlx::PgPool;

use crate::dto::stock::{StockMovementFeed, StockMovementPage};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::scope::ProductId;
use crate::services::pagination::parse_pagination;
use crate::services::stock::{MovementQuery, adjust_stock, business_movements, parse_adjustment, product_movements};

/// Parámetros de `GET /stock-movements`.
#[derive(Debug, rocket::FromForm)]
pub struct MovementParams<'r> {
    product_id: Option<&'r str>,
    reason: Option<&'r str>,
    device_id: Option<&'r str>,
    from: Option<&'r str>,
    to: Option<&'r str>,
    cursor: Option<&'r str>,
    limit: Option<&'r str>,
}

#[patch("/products/<id>/stock", data = "<body>")]
pub async fn patch_stock(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: ProductId,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let adjustment = parse_adjustment(&body)?;
    let key = idempotency.request(&body);
    adjust_stock(pool, bus, session.scope(), id, &adjustment, key.as_ref()).await
}

#[get("/products/<id>/stock-movements?<limit>&<offset>")]
pub async fn product_history(
    pool: &State<PgPool>,
    session: DeviceSession,
    id: ProductId,
    limit: Option<&str>,
    offset: Option<&str>,
) -> Result<Json<StockMovementPage>, ApiError> {
    let page = parse_pagination(limit, offset)?;
    Ok(Json(product_movements(pool, session.scope(), id, page).await?))
}

#[get("/stock-movements?<params..>")]
pub async fn business_history(
    pool: &State<PgPool>,
    session: DeviceSession,
    params: MovementParams<'_>,
) -> Result<Json<StockMovementFeed>, ApiError> {
    let query = MovementQuery {
        product_id: params.product_id,
        reason: params.reason,
        device_id: params.device_id,
        from: params.from,
        to: params.to,
        cursor: params.cursor,
        limit: params.limit,
    };
    Ok(Json(business_movements(pool, session.scope(), &query).await?))
}
