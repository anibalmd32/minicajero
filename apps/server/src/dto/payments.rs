use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use ts_rs::TS;

use super::cents::Cents;
use super::customers::CustomerBody;
use super::invoices::InvoiceDetailBody;
use super::numbers::RateValue;
use crate::models::{InvoiceStatus, PaymentCurrency};
use crate::scope::{CustomerId, DeviceId, InvoiceId, PaymentId};

/// Abono a una factura fiada: montos en ambas monedas (los Bs tal como se recibieron) y la tasa usada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PaymentBody {
    pub id: PaymentId,
    pub invoice_id: InvoiceId,
    pub amount_usd_cents: Cents,
    pub amount_bs_cents: Cents,
    pub currency: PaymentCurrency,
    pub rate: RateValue,
    pub notes: Option<String>,
    pub device_id: Option<DeviceId>,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
}

/// Respuesta de `POST /invoices/:id/payments`: el abono y la factura actualizada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoicePaymentResult {
    pub payment: PaymentBody,
    pub invoice: InvoiceDetailBody,
}

/// Parte de un abono global: el abono, el número de su factura y si quedó saldada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AppliedPayment {
    #[serde(flatten)]
    pub payment: PaymentBody,
    pub invoice_number: i64,
    pub invoice_settled: bool,
}

/// Respuesta de `POST /customers/:id/payments`: el cliente con su saldo nuevo y un abono por factura (FIFO).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CustomerPaymentResult {
    pub customer: CustomerBody,
    pub amount_usd_cents: Cents,
    pub amount_bs_cents: Cents,
    pub currency: PaymentCurrency,
    pub rate: RateValue,
    pub payments: Vec<AppliedPayment>,
}

/// Contenido de `payment.created` y `payment.deleted`: el abono y los saldos nuevos de la factura y del cliente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PaymentChangedPayload {
    pub id: PaymentId,
    pub invoice_id: InvoiceId,
    pub invoice_number: i64,
    pub invoice_status: InvoiceStatus,
    pub amount_usd_cents: Cents,
    pub amount_bs_cents: Cents,
    pub invoice_balance_usd_cents: Cents,
    pub customer_id: Option<CustomerId>,
    pub customer_balance_usd_cents: Option<Cents>,
}
