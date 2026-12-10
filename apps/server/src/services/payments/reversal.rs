//! `DELETE /payments/:id`: revierte un abono registrado por error.

use rocket::http::Status;
use sqlx::{PgConnection, PgPool};

use super::changed_payload;
use crate::db;
use crate::dto::invoices::InvoiceDetailBody;
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::InvoiceStatus;
use crate::repositories::{invoices, payments};
use crate::scope::{BusinessScope, PaymentId};
use crate::services::invoices::{find_invoice, load_invoice};

fn not_found() -> ApiError {
    ApiError::NotFound("Abono no encontrado".into())
}

async fn reverse(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    id: PaymentId,
) -> Result<InvoiceDetailBody, ApiError> {
    let payment = payments::find(conn, scope, id).await?.ok_or_else(not_found)?;
    invoices::lock(conn, scope, &[payment.invoice_id.0]).await?;
    let invoice = find_invoice(conn, scope, payment.invoice_id).await?;
    if invoice.status == InvoiceStatus::Void.as_str() {
        let message = format!(
            "La factura #{} está anulada: sus abonos se conservan como registro",
            invoice.number
        );
        return Err(ApiError::Conflict { message, details: None });
    }
    if !payments::delete(conn, scope, id).await? {
        return Err(not_found());
    }
    invoices::set_credit_status(conn, scope, invoice.id, InvoiceStatus::Pending.as_str()).await?;
    let payload = changed_payload(conn, scope, &payment).await?;
    pending.record(conn, scope, Event::PaymentDeleted(payload)).await?;
    load_invoice(conn, scope, invoice.id).await
}

/// Elimina el abono y la factura vuelve a `pending`. 404 si no es del negocio; 409 si su factura está anulada.
pub async fn delete_payment(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: PaymentId,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let invoice = reverse(&mut tx, &mut pending, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &invoice).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
