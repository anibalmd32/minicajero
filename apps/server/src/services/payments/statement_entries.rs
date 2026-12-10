//! Movimientos del estado de cuenta en orden cronológico (la factura antes que sus abonos si comparten fecha) con
//! el saldo acumulado, como `buildStatementEntries` de 1.x.

use minicajero_domain::Rate;

use crate::dto::cents::Cents;
use crate::dto::numbers::RateValue;
use crate::dto::statement::StatementEntry;
use crate::errors::ApiError;
use crate::models::{InvoiceStatus, PaymentCurrency, PaymentType};
use crate::repositories::payments::{StatementInvoiceRow, StatementPaymentRow};

fn corrupt() -> ApiError {
    ApiError::Internal("estado de cuenta con datos inválidos".into())
}

fn rate(scaled: i64) -> Result<RateValue, ApiError> {
    Rate::from_scaled(scaled).map(RateValue).map_err(|_| corrupt())
}

fn invoice_entry(row: &StatementInvoiceRow) -> Result<StatementEntry, ApiError> {
    let payment_type = PaymentType::parse(&row.payment_type).ok_or_else(corrupt)?;
    let status = InvoiceStatus::parse(&row.status).ok_or_else(corrupt)?;
    let cash = payment_type == PaymentType::Cash;
    let paid = |cents: i64| Cents(if cash { cents } else { 0 });
    Ok(StatementEntry {
        kind: "invoice".into(),
        date: row.created_at,
        invoice_id: row.id,
        invoice_number: row.number,
        invoice_status: status,
        payment_type: Some(payment_type),
        payment_id: None,
        currency: None,
        rate: rate(row.rate_scaled)?,
        notes: None,
        charge_usd_cents: Cents(row.total_usd_cents),
        charge_bs_cents: Cents(row.total_bs_cents),
        credit_usd_cents: paid(row.total_usd_cents),
        credit_bs_cents: paid(row.total_bs_cents),
        balance_usd_cents: Cents(0),
        counts: status != InvoiceStatus::Void,
    })
}

fn payment_entry(row: &StatementPaymentRow) -> Result<StatementEntry, ApiError> {
    let status = InvoiceStatus::parse(&row.invoice_status).ok_or_else(corrupt)?;
    let payment = &row.payment;
    Ok(StatementEntry {
        kind: "payment".into(),
        date: payment.created_at,
        invoice_id: payment.invoice_id,
        invoice_number: row.invoice_number,
        invoice_status: status,
        payment_type: None,
        payment_id: Some(payment.id),
        currency: Some(PaymentCurrency::parse(&payment.currency).ok_or_else(corrupt)?),
        rate: rate(payment.rate_scaled)?,
        notes: payment.notes.clone(),
        charge_usd_cents: Cents(0),
        charge_bs_cents: Cents(0),
        credit_usd_cents: Cents(payment.amount_usd_cents),
        credit_bs_cents: Cents(payment.amount_bs_cents),
        balance_usd_cents: Cents(0),
        counts: status != InvoiceStatus::Void,
    })
}

fn order_key(entry: &StatementEntry) -> (time::OffsetDateTime, bool, uuid::Uuid) {
    let id = entry.payment_id.map_or(entry.invoice_id.0, |payment| payment.0);
    (entry.date, entry.kind != "invoice", id)
}

/// Ordena los movimientos y calcula el saldo acumulado.
pub fn build_entries(
    invoices: &[StatementInvoiceRow],
    payments: &[StatementPaymentRow],
) -> Result<Vec<StatementEntry>, ApiError> {
    let mut entries = invoices.iter().map(invoice_entry).collect::<Result<Vec<_>, _>>()?;
    entries.extend(payments.iter().map(payment_entry).collect::<Result<Vec<_>, _>>()?);
    entries.sort_by_key(order_key);
    let mut balance = 0_i64;
    for entry in &mut entries {
        if entry.counts {
            balance += entry.charge_usd_cents.0 - entry.credit_usd_cents.0;
        }
        entry.balance_usd_cents = Cents(balance);
    }
    Ok(entries)
}
