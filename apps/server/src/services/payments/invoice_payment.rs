//! `POST /invoices/:id/payments`: abono a una factura fiada pendiente.

use minicajero_domain::payments::fit_to_balance;
use rocket::http::Status;
use sqlx::{PgConnection, PgPool};

use super::apply::{Target, apply_payment};
use super::guards::{convert, ensure_payable, exceeds_balance, rate_for_payment};
use super::input::PaymentRequest;
use super::to_body;
use crate::db;
use crate::dto::payments::InvoicePaymentResult;
use crate::errors::ApiError;
use crate::events::{EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::repositories::invoices;
use crate::scope::{BusinessScope, InvoiceId};
use crate::services::invoices::{find_invoice, load_invoice};

async fn pay_invoice(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    id: InvoiceId,
    request: &PaymentRequest,
) -> Result<InvoicePaymentResult, ApiError> {
    invoices::lock(conn, scope, &[id.0]).await?;
    let invoice = find_invoice(conn, scope, id).await?;
    ensure_payable(&invoice)?;
    let rate = rate_for_payment(conn, scope, request).await?;
    let balance = invoice.balance_usd_cents;
    let fitted = fit_to_balance(convert(request, rate)?, request.domain_currency(), balance);
    let subject = format!("de la factura #{}", invoice.number);
    let amounts = fitted.ok_or_else(|| exceeds_balance(&subject, balance, request, rate))?;
    let target = Target {
        invoice_id: id,
        balance_usd_cents: balance,
    };
    let payment = apply_payment(conn, pending, scope, target, amounts, request, rate).await?;
    Ok(InvoicePaymentResult {
        payment: to_body(payment)?,
        invoice: load_invoice(conn, scope, id).await?,
    })
}

/// Registra el abono con la tasa vigente; si el saldo llega a 0 la factura pasa a `paid`. 404 si la factura no es
/// del negocio; 409 si no está pendiente, si la tasa cambió o si el abono supera el saldo.
pub async fn record_invoice_payment(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: InvoiceId,
    request: &PaymentRequest,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let result = pay_invoice(&mut tx, &mut pending, scope, id, request).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Created, &result).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
