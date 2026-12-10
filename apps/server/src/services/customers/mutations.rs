use rocket::http::Status;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

use super::errors::{duplicate_document, has_invoices};
use super::validation::{CustomerData, validate_customer};
use super::{load_customer, not_found};
use crate::db;
use crate::dto::changes::EntityChangedPayload;
use crate::errors::{ApiError, is_foreign_key_violation, is_unique_violation};
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::ChangeAction;
use crate::repositories::customers;
use crate::scope::{BusinessScope, CustomerId};
use crate::services::inputs::as_object;

const DOCUMENT_INDEX: &str = "customers_document_key";
const INVOICE_REFERENCE: &str = "invoices_customer_fkey";

fn changed(id: CustomerId, action: ChangeAction) -> Event {
    Event::CustomerChanged(EntityChangedPayload { id: id.0, action })
}

async fn ensure_document_free(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &CustomerData,
    own: Option<CustomerId>,
) -> Result<(), ApiError> {
    let existing = customers::find_id_by_document(conn, scope, data.doc_type.as_str(), &data.doc_number).await?;
    match existing {
        Some(existing) if Some(existing) != own => Err(duplicate_document(data)),
        _ => Ok(()),
    }
}

fn map_unique(error: sqlx::Error, data: &CustomerData) -> ApiError {
    if is_unique_violation(&error, DOCUMENT_INDEX) {
        return duplicate_document(data);
    }
    error.into()
}

/// Registra un cliente; 409 si el documento ya existe en el negocio.
pub async fn create_customer(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let data = validate_customer(as_object(body)?)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    ensure_document_free(&mut tx, scope, &data, None).await?;
    let id = customers::insert(&mut tx, scope, &data.to_record())
        .await
        .map_err(|error| map_unique(error, &data))?;
    pending
        .record(&mut tx, scope, changed(id, ChangeAction::Created))
        .await?;
    let customer = load_customer(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Created, &customer).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}

/// Reemplaza los datos de un cliente; 404 si no es del negocio y 409 si el documento es de otro cliente.
pub async fn update_customer(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: CustomerId,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let data = validate_customer(as_object(body)?)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    load_customer(&mut tx, scope, id).await?;
    ensure_document_free(&mut tx, scope, &data, Some(id)).await?;
    let updated = customers::update(&mut tx, scope, id, &data.to_record())
        .await
        .map_err(|error| map_unique(error, &data))?;
    if updated {
        pending
            .record(&mut tx, scope, changed(id, ChangeAction::Updated))
            .await?;
    }
    let customer = load_customer(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &customer).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}

async fn remove_without_invoices(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: CustomerId,
) -> Result<(), ApiError> {
    let invoices = customers::invoice_count(conn, scope, id).await?;
    if invoices > 0 {
        return Err(has_invoices(invoices));
    }
    let deleted = customers::delete(conn, scope, id).await.map_err(|error| match error {
        error if is_foreign_key_violation(&error, INVOICE_REFERENCE) => has_invoices(0),
        error => error.into(),
    })?;
    deleted.then_some(()).ok_or_else(not_found)
}

/// Elimina un cliente sin facturas; 404 si no es del negocio y 409 si tiene facturas.
pub async fn delete_customer(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: CustomerId,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    remove_without_invoices(&mut tx, scope, id).await?;
    pending
        .record(&mut tx, scope, changed(id, ChangeAction::Deleted))
        .await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::NoContent, &()).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
