use minicajero_domain::Rate;
use minicajero_domain::payments::PaymentAmounts;
use sqlx::PgConnection;

use super::changed_payload;
use super::input::PaymentRequest;
use crate::errors::ApiError;
use crate::events::{Event, PendingEvents};
use crate::models::InvoiceStatus;
use crate::repositories::invoices;
use crate::repositories::payments::{self, NewPayment, PaymentRow};
use crate::scope::{BusinessScope, InvoiceId};

/// Factura a la que se aplica un abono, con su saldo antes de abonar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub invoice_id: InvoiceId,
    pub balance_usd_cents: i64,
}

/// Guarda el abono, salda la factura si llega a 0 y registra `payment.created`.
pub async fn apply_payment(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    target: Target,
    amounts: PaymentAmounts,
    request: &PaymentRequest,
    rate: Rate,
) -> Result<PaymentRow, ApiError> {
    let new = NewPayment {
        invoice_id: target.invoice_id,
        amount_usd_cents: amounts.usd_cents,
        amount_bs_cents: amounts.bs_cents,
        currency: request.currency.as_str(),
        rate_scaled: rate.scaled(),
        notes: request.notes.as_deref(),
    };
    let id = payments::insert(conn, scope, &new).await?;
    if amounts.usd_cents >= target.balance_usd_cents {
        invoices::set_credit_status(conn, scope, target.invoice_id, InvoiceStatus::Paid.as_str()).await?;
    }
    let payment = payments::find(conn, scope, id)
        .await?
        .ok_or_else(|| ApiError::Internal("abono recién creado no encontrado".into()))?;
    let payload = changed_payload(conn, scope, &payment).await?;
    pending.record(conn, scope, Event::PaymentCreated(payload)).await?;
    Ok(payment)
}
