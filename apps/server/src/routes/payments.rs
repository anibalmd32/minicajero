use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{delete, get, post};
use sqlx::PgPool;

use crate::dto::statement::CustomerStatement;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::scope::{CustomerId, PaymentId};
use crate::services::payments::{customer_statement, delete_payment, parse_payment, record_customer_payment};

#[post("/customers/<id>/payments", data = "<body>")]
pub async fn pay_customer(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: CustomerId,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let request = parse_payment(&body)?;
    let key = idempotency.request(&body);
    record_customer_payment(pool, bus, session.scope(), id, &request, key.as_ref()).await
}

#[delete("/payments/<id>")]
pub async fn remove(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: PaymentId,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&Value::Null);
    delete_payment(pool, bus, session.scope(), id, key.as_ref()).await
}

#[get("/customers/<id>/statement")]
pub async fn statement(
    pool: &State<PgPool>,
    session: DeviceSession,
    id: CustomerId,
) -> Result<Json<CustomerStatement>, ApiError> {
    Ok(Json(customer_statement(pool, session.scope(), id).await?))
}
