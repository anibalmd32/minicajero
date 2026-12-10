use rocket::http::Status;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

use super::errors::{duplicate_code, has_movements, in_use};
use super::validation::{ProductData, validate_new_product, validate_product_update};
use super::{find_product, load_product};
use crate::db;
use crate::dto::changes::EntityChangedPayload;
use crate::errors::{ApiError, is_foreign_key_violation, is_unique_violation};
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::ChangeAction;
use crate::repositories::{products, stock_movements};
use crate::scope::{BusinessScope, ProductId};
use crate::services::inputs::as_object;
use crate::services::stock::record_initial_stock;

const CODE_INDEX: &str = "products_code_key";
const SALE_REFERENCE: &str = "invoice_items_product_fkey";

fn changed(id: ProductId, action: ChangeAction) -> Event {
    Event::ProductChanged(EntityChangedPayload { id: id.0, action })
}

async fn ensure_code_free(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &ProductData,
    own: Option<ProductId>,
) -> Result<(), ApiError> {
    let Some(code) = data.code.as_deref() else {
        return Ok(());
    };
    match products::find_id_by_code(conn, scope, code).await? {
        Some(existing) if Some(existing) != own => Err(duplicate_code(code)),
        _ => Ok(()),
    }
}

fn map_unique(error: sqlx::Error, data: &ProductData) -> ApiError {
    match data.code.as_deref() {
        Some(code) if is_unique_violation(&error, CODE_INDEX) => duplicate_code(code),
        _ => error.into(),
    }
}

/// Registra un producto; 409 si el código ya existe en el negocio.
pub async fn create_product(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let (data, stock) = validate_new_product(as_object(body)?)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    ensure_code_free(&mut tx, scope, &data, None).await?;
    let id = products::insert(&mut tx, scope, &data.to_record())
        .await
        .map_err(|error| map_unique(error, &data))?;
    pending
        .record(&mut tx, scope, changed(id, ChangeAction::Created))
        .await?;
    record_initial_stock(&mut tx, &mut pending, scope, id, stock).await?;
    let product = load_product(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Created, &product).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}

/// Reemplaza código, nombre, precio y estado; 404 si no es del negocio y 409 si el código es de otro producto.
pub async fn update_product(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: ProductId,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let body = as_object(body)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let data = validate_product_update(body, &find_product(&mut tx, scope, id).await?)?;
    ensure_code_free(&mut tx, scope, &data, Some(id)).await?;
    let updated = products::update(&mut tx, scope, id, &data.to_record())
        .await
        .map_err(|error| map_unique(error, &data))?;
    if updated {
        pending
            .record(&mut tx, scope, changed(id, ChangeAction::Updated))
            .await?;
    }
    let product = load_product(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &product).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}

async fn remove_unused(conn: &mut PgConnection, scope: &BusinessScope, id: ProductId) -> Result<(), ApiError> {
    find_product(conn, scope, id).await?;
    let sales = products::sales_count(conn, scope, id).await?;
    if sales > 0 {
        return Err(in_use(sales));
    }
    if stock_movements::count_for_product(conn, scope, id).await? > 0 {
        return Err(has_movements());
    }
    let deleted = products::delete(conn, scope, id).await;
    deleted.map(|_| ()).map_err(|error| match error {
        error if is_foreign_key_violation(&error, SALE_REFERENCE) => in_use(0),
        error => error.into(),
    })
}

/// Elimina un producto sin ventas; 404 si no es del negocio y 409 (sugiriendo desactivarlo) si tiene ventas.
pub async fn delete_product(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: ProductId,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    remove_unused(&mut tx, scope, id).await?;
    pending
        .record(&mut tx, scope, changed(id, ChangeAction::Deleted))
        .await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::NoContent, &()).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
