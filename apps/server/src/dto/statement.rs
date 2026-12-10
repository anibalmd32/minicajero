use serde::Serialize;
use time::OffsetDateTime;
use ts_rs::TS;

use super::cents::Cents;
use super::customers::CustomerBody;
use super::numbers::RateValue;
use crate::models::{InvoiceStatus, PaymentCurrency, PaymentType};
use crate::scope::{InvoiceId, PaymentId};

/// Factura pendiente del cliente con lo abonado y su saldo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PendingInvoiceBody {
    pub id: InvoiceId,
    pub number: i64,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
    pub total_usd_cents: Cents,
    pub total_bs_cents: Cents,
    pub rate: RateValue,
    pub payments_usd_cents: Cents,
    pub payments_bs_cents: Cents,
    pub balance_usd_cents: Cents,
}

/// Movimiento del estado de cuenta: una factura es un cargo (las de contado llevan su pago en `credit_*`) y un
/// abono es un crédito. `counts` es `false` en lo anulado, que no mueve el saldo acumulado `balance_usd_cents`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StatementEntry {
    pub kind: String,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub date: OffsetDateTime,
    pub invoice_id: InvoiceId,
    pub invoice_number: i64,
    pub invoice_status: InvoiceStatus,
    pub payment_type: Option<PaymentType>,
    pub payment_id: Option<PaymentId>,
    pub currency: Option<PaymentCurrency>,
    pub rate: RateValue,
    pub notes: Option<String>,
    pub charge_usd_cents: Cents,
    pub charge_bs_cents: Cents,
    pub credit_usd_cents: Cents,
    pub credit_bs_cents: Cents,
    pub balance_usd_cents: Cents,
    pub counts: bool,
}

/// Totales del estado de cuenta, sin lo anulado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StatementSummary {
    pub balance_usd_cents: Cents,
    pub credit_sales_usd_cents: Cents,
    pub cash_sales_usd_cents: Cents,
    pub payments_usd_cents: Cents,
    pub payments_bs_cents: Cents,
    pub invoices: i64,
    pub pending_invoices: i64,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub oldest_pending_at: Option<OffsetDateTime>,
}

/// Estado de cuenta del cliente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CustomerStatement {
    pub customer: CustomerBody,
    pub summary: StatementSummary,
    pub pending_invoices: Vec<PendingInvoiceBody>,
    pub entries: Vec<StatementEntry>,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub generated_at: OffsetDateTime,
}
