//! `POST /invoices/:id/void`, igual a `voidInvoice` de 1.x: marca la factura como anulada (no se borra), devuelve
//! el stock y conserva los abonos, con el monto a reintegrar y un aviso.

use minicajero_domain::money::format_dual;
use minicajero_domain::text::collapse_spaces;
use minicajero_domain::validation::{StringOptions, Validator};
use rocket::http::Status;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

use super::{changed_payload, find_invoice, load_invoice};
use crate::db;
use crate::dto::cents::Cents;
use crate::dto::invoices::VoidedInvoiceBody;
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::StockReason;
use crate::repositories::invoices::{self, InvoiceRow};
use crate::repositories::settings;
use crate::scope::{BusinessScope, InvoiceId};
use crate::services::inputs::as_object;
use crate::services::stock::{StockDelta, apply_deltas};

const REASON_MAX_LENGTH: usize = 200;

/// Motivo opcional (200 como máximo), con los espacios compactados.
pub fn parse_void_reason(body: &Value) -> Result<Option<String>, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let reason = validator.optional_string("reason", &StringOptions::max(REASON_MAX_LENGTH));
    validator.finish_with("Revisa los datos de la anulación")?;
    Ok(reason.map(|reason| collapse_spaces(&reason)))
}

fn already_void(row: &InvoiceRow) -> ApiError {
    ApiError::Conflict {
        message: format!("La factura #{} ya está anulada", row.number),
        details: None,
    }
}

async fn refund_warning(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    row: &InvoiceRow,
) -> Result<Option<String>, ApiError> {
    if row.payments_usd_cents <= 0 {
        return Ok(None);
    }
    let bs_first = settings::find(conn, scope)
        .await?
        .is_some_and(|s| s.display_currency == "VES");
    let amount = format_dual(row.payments_usd_cents, row.payments_bs_cents, bs_first);
    Ok(Some(format!(
        "La factura #{} tenía abonos por {amount}. Los abonos quedan registrados y no se reintegran automáticamente: devuélvelos al cliente si corresponde.",
        row.number
    )))
}

async fn restore_stock(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    id: InvoiceId,
) -> Result<(), ApiError> {
    let items = invoices::list_items(conn, scope, id).await?;
    let to_delta = |item: invoices::ItemRow| StockDelta {
        product_id: item.product_id,
        delta: item.quantity,
        reason: StockReason::Void,
        note: None,
        invoice_id: Some(id.0),
    };
    apply_deltas(conn, pending, scope, items.into_iter().map(to_delta).collect()).await?;
    Ok(())
}

async fn apply_void(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    id: InvoiceId,
    reason: Option<&str>,
) -> Result<VoidedInvoiceBody, ApiError> {
    let before = find_invoice(conn, scope, id).await?;
    if before.status == "void" || !invoices::mark_void(conn, scope, id, reason).await? {
        return Err(already_void(&before));
    }
    let payload = changed_payload(conn, scope, id).await?;
    pending.record(conn, scope, Event::InvoiceVoided(payload)).await?;
    restore_stock(conn, pending, scope, id).await?;
    Ok(VoidedInvoiceBody {
        warning: refund_warning(conn, scope, &before).await?,
        refund_usd_cents: Cents(before.payments_usd_cents),
        refund_bs_cents: Cents(before.payments_bs_cents),
        invoice: load_invoice(conn, scope, id).await?,
    })
}

/// Anula la factura: 404 si no es del negocio y 409 si ya estaba anulada.
pub async fn void_invoice(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: InvoiceId,
    reason: Option<&str>,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let voided = apply_void(&mut tx, &mut pending, scope, id, reason).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &voided).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
