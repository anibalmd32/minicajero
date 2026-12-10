use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{get, post};
use sqlx::PgPool;

use crate::dto::invoices::{InvoiceDetailBody, InvoicePage};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::scope::InvoiceId;
use crate::services::invoices::{
    InvoiceQuery, create_invoice, get_invoice, parse_sale, parse_void_reason, search_invoices, void_invoice,
};
use crate::services::pagination::parse_pagination;
use crate::services::payments::{parse_payment, record_invoice_payment};

/// Parámetros de `GET /invoices`.
#[derive(Debug, rocket::FromForm)]
pub struct InvoiceParams<'r> {
    q: Option<&'r str>,
    status: Option<&'r str>,
    payment_type: Option<&'r str>,
    customer_id: Option<&'r str>,
    from: Option<&'r str>,
    to: Option<&'r str>,
    limit: Option<&'r str>,
    offset: Option<&'r str>,
}

#[get("/invoices?<params..>")]
pub async fn list(
    pool: &State<PgPool>,
    session: DeviceSession,
    params: InvoiceParams<'_>,
) -> Result<Json<InvoicePage>, ApiError> {
    let page = parse_pagination(params.limit, params.offset)?;
    let query = InvoiceQuery {
        q: params.q,
        status: params.status,
        payment_type: params.payment_type,
        customer_id: params.customer_id,
        from: params.from,
        to: params.to,
    };
    Ok(Json(search_invoices(pool, session.scope(), &query, page).await?))
}

#[post("/invoices", data = "<body>")]
pub async fn create(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let sale = parse_sale(&body)?;
    let key = idempotency.request(&body);
    create_invoice(pool, bus, session.scope(), &sale, key.as_ref()).await
}

#[get("/invoices/<id>")]
pub async fn get(
    pool: &State<PgPool>,
    session: DeviceSession,
    id: InvoiceId,
) -> Result<Json<InvoiceDetailBody>, ApiError> {
    Ok(Json(get_invoice(pool, session.scope(), id).await?))
}

#[post("/invoices/<id>/void", data = "<body>")]
pub async fn void(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: InvoiceId,
    body: Option<Json<Value>>,
) -> Result<IdempotentResponse, ApiError> {
    let body = body.map_or_else(|| Value::Object(Default::default()), Json::into_inner);
    let reason = parse_void_reason(&body)?;
    let key = idempotency.request(&body);
    void_invoice(pool, bus, session.scope(), id, reason.as_deref(), key.as_ref()).await
}

#[post("/invoices/<id>/payments", data = "<body>")]
pub async fn pay(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: InvoiceId,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let request = parse_payment(&body)?;
    let key = idempotency.request(&body);
    record_invoice_payment(pool, bus, session.scope(), id, &request, key.as_ref()).await
}
