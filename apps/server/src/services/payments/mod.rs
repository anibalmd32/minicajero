//! Fiado: abonos por factura, abono global por cliente, reversión y estado de cuenta.

mod apply;
mod customer_payment;
mod guards;
mod input;
mod invoice_payment;
mod reversal;
mod statement;
mod statement_entries;

use minicajero_domain::Rate;
use sqlx::PgConnection;

pub use customer_payment::record_customer_payment;
pub use input::{PAYMENT_ERROR_MESSAGE, PaymentRequest, parse_payment};
pub use invoice_payment::record_invoice_payment;
pub use reversal::delete_payment;
pub use statement::customer_statement;

use crate::dto::cents::Cents;
use crate::dto::numbers::RateValue;
use crate::dto::payments::{PaymentBody, PaymentChangedPayload};
use crate::errors::ApiError;
use crate::models::PaymentCurrency;
use crate::repositories::payments::{self, PaymentRow};
use crate::scope::{BusinessScope, InvoiceId};
use crate::services::invoices::{find_invoice, to_fields};

/// Abono en la forma de la API.
pub fn to_body(row: PaymentRow) -> Result<PaymentBody, ApiError> {
    let corrupt = || ApiError::Internal("abono guardado con datos inválidos".into());
    Ok(PaymentBody {
        id: row.id,
        invoice_id: row.invoice_id,
        amount_usd_cents: Cents(row.amount_usd_cents),
        amount_bs_cents: Cents(row.amount_bs_cents),
        currency: PaymentCurrency::parse(&row.currency).ok_or_else(corrupt)?,
        rate: RateValue(Rate::from_scaled(row.rate_scaled).map_err(|_| corrupt())?),
        notes: row.notes,
        device_id: row.device_id,
        created_at: row.created_at,
    })
}

/// Abonos de una factura, del más antiguo al más reciente.
pub async fn invoice_payments(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
) -> Result<Vec<PaymentBody>, ApiError> {
    let rows = payments::list(conn, scope, &[], Some(id)).await?;
    rows.into_iter().map(to_body).collect()
}

/// Contenido de `payment.created` o `payment.deleted` con los saldos tras el cambio.
pub async fn changed_payload(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    payment: &PaymentRow,
) -> Result<PaymentChangedPayload, ApiError> {
    let invoice = to_fields(find_invoice(conn, scope, payment.invoice_id).await?)?;
    let customer_balance = match invoice.customer_id {
        Some(id) => Some(
            crate::services::customers::load_customer(conn, scope, id)
                .await?
                .balance_usd_cents,
        ),
        None => None,
    };
    Ok(PaymentChangedPayload {
        id: payment.id,
        invoice_id: invoice.id,
        invoice_number: invoice.number,
        invoice_status: invoice.status,
        amount_usd_cents: Cents(payment.amount_usd_cents),
        amount_bs_cents: Cents(payment.amount_bs_cents),
        invoice_balance_usd_cents: invoice.balance_usd_cents,
        customer_id: invoice.customer_id,
        customer_balance_usd_cents: customer_balance,
    })
}
