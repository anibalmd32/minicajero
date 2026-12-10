use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{delete, get, post, put};
use sqlx::PgPool;

use crate::dto::customers::{CustomerBody, CustomerPage};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::scope::CustomerId;
use crate::services::customers::{create_customer, delete_customer, get_customer, search_customers, update_customer};
use crate::services::pagination::{parse_flag, parse_pagination};

#[get("/customers?<q>&<debtors>&<limit>&<offset>")]
pub async fn list(
    pool: &State<PgPool>,
    session: DeviceSession,
    q: Option<&str>,
    debtors: Option<&str>,
    limit: Option<&str>,
    offset: Option<&str>,
) -> Result<Json<CustomerPage>, ApiError> {
    let page = parse_pagination(limit, offset)?;
    let debtors_only = parse_flag(debtors, "debtors")?.unwrap_or(false);
    Ok(Json(
        search_customers(pool, session.scope(), q, debtors_only, page).await?,
    ))
}

#[post("/customers", data = "<body>")]
pub async fn create(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&body);
    create_customer(pool, bus, session.scope(), &body, key.as_ref()).await
}

#[get("/customers/<id>")]
pub async fn get(pool: &State<PgPool>, session: DeviceSession, id: CustomerId) -> Result<Json<CustomerBody>, ApiError> {
    Ok(Json(get_customer(pool, session.scope(), id).await?))
}

#[put("/customers/<id>", data = "<body>")]
pub async fn update(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: CustomerId,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&body);
    update_customer(pool, bus, session.scope(), id, &body, key.as_ref()).await
}

#[delete("/customers/<id>")]
pub async fn remove(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: CustomerId,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&Value::Null);
    delete_customer(pool, bus, session.scope(), id, key.as_ref()).await
}
