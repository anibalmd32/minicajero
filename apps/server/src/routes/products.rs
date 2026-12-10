use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{delete, get, post, put};
use sqlx::PgPool;

use crate::dto::products::{ProductBody, ProductPage};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::scope::ProductId;
use crate::services::pagination::{parse_flag, parse_pagination};
use crate::services::products::{
    ProductFlags, create_product, delete_product, get_product, get_product_by_code, search_products, update_product,
};

/// Parámetros del listado de productos.
#[derive(Debug, rocket::FromForm)]
pub struct ProductQuery<'r> {
    q: Option<&'r str>,
    active: Option<&'r str>,
    low_stock: Option<&'r str>,
    out_of_stock: Option<&'r str>,
    limit: Option<&'r str>,
    offset: Option<&'r str>,
}

#[get("/products?<query..>")]
pub async fn list(
    pool: &State<PgPool>,
    session: DeviceSession,
    query: ProductQuery<'_>,
) -> Result<Json<ProductPage>, ApiError> {
    let page = parse_pagination(query.limit, query.offset)?;
    let flags = ProductFlags {
        active: parse_flag(query.active, "active")?,
        low_stock: parse_flag(query.low_stock, "low_stock")?.unwrap_or(false),
        out_of_stock: parse_flag(query.out_of_stock, "out_of_stock")?.unwrap_or(false),
    };
    Ok(Json(
        search_products(pool, session.scope(), query.q, flags, page).await?,
    ))
}

#[get("/products/by-code?<code>")]
pub async fn by_code(
    pool: &State<PgPool>,
    session: DeviceSession,
    code: Option<&str>,
) -> Result<Json<ProductBody>, ApiError> {
    Ok(Json(
        get_product_by_code(pool, session.scope(), code.unwrap_or_default()).await?,
    ))
}

#[post("/products", data = "<body>")]
pub async fn create(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&body);
    create_product(pool, bus, session.scope(), &body, key.as_ref()).await
}

#[get("/products/<id>")]
pub async fn get(pool: &State<PgPool>, session: DeviceSession, id: ProductId) -> Result<Json<ProductBody>, ApiError> {
    Ok(Json(get_product(pool, session.scope(), id).await?))
}

#[put("/products/<id>", data = "<body>")]
pub async fn update(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: ProductId,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&body);
    update_product(pool, bus, session.scope(), id, &body, key.as_ref()).await
}

#[delete("/products/<id>")]
pub async fn remove(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: ProductId,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&Value::Null);
    delete_product(pool, bus, session.scope(), id, key.as_ref()).await
}
