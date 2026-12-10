use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use ts_rs::TS;
use uuid::Uuid;

use super::cents::Cents;
use super::customers::CustomerBody;
use super::numbers::{PercentValue, RateValue};
use super::payments::PaymentBody;
use crate::models::{InvoiceStatus, PaymentType};
use crate::scope::{CustomerId, DeviceId, InvoiceId, ProductId};

/// Datos de una factura: el snapshot de montos fijado al vender, lo abonado y el saldo pendiente.
/// `payments_*` suma solo los abonos (en una de contado vale 0 aunque esté pagada).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoiceFields {
    pub id: InvoiceId,
    pub number: i64,
    pub customer_id: Option<CustomerId>,
    pub status: InvoiceStatus,
    pub payment_type: PaymentType,
    pub rate: RateValue,
    pub tax_percent: PercentValue,
    pub subtotal_usd_cents: Cents,
    pub tax_usd_cents: Cents,
    pub total_usd_cents: Cents,
    pub subtotal_bs_cents: Cents,
    pub tax_bs_cents: Cents,
    pub total_bs_cents: Cents,
    pub notes: Option<String>,
    pub device_id: Option<DeviceId>,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub voided_at: Option<OffsetDateTime>,
    pub void_reason: Option<String>,
    pub payments_usd_cents: Cents,
    pub payments_bs_cents: Cents,
    pub balance_usd_cents: Cents,
    pub items_count: i64,
}

/// Cliente resumido de una factura del listado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoiceCustomerSummary {
    pub id: CustomerId,
    pub name: String,
    pub document: String,
}

/// Factura del listado, con el cliente resumido (`null` si es consumidor final).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoiceSummaryBody {
    #[serde(flatten)]
    pub invoice: InvoiceFields,
    pub customer: Option<InvoiceCustomerSummary>,
}

/// Línea de factura con su snapshot y el código actual del producto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoiceItemBody {
    #[ts(type = "string")]
    pub id: Uuid,
    pub invoice_id: InvoiceId,
    pub product_id: ProductId,
    pub product_code: Option<String>,
    pub product_name: String,
    pub quantity: i32,
    pub unit_price_usd_cents: Cents,
    pub unit_price_bs_cents: Cents,
    pub line_total_usd_cents: Cents,
    pub line_total_bs_cents: Cents,
}

/// Factura con sus líneas y el cliente completo (con su saldo).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoiceDetailBody {
    #[serde(flatten)]
    pub invoice: InvoiceFields,
    pub customer: Option<CustomerBody>,
    pub items: Vec<InvoiceItemBody>,
    pub payments: Vec<PaymentBody>,
}

/// Totales de todas las facturas que cumplen el filtro. Los montos excluyen las anuladas; `collected_usd_cents`
/// es el total de las de contado más los abonos de las fiadas; `balance_usd_cents`, el saldo de las pendientes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoiceTotals {
    pub invoices: i64,
    pub voided: i64,
    pub subtotal_usd_cents: Cents,
    pub tax_usd_cents: Cents,
    pub total_usd_cents: Cents,
    pub subtotal_bs_cents: Cents,
    pub tax_bs_cents: Cents,
    pub total_bs_cents: Cents,
    pub payments_usd_cents: Cents,
    pub collected_usd_cents: Cents,
    pub balance_usd_cents: Cents,
}

/// Página del listado de facturas con los totales de todo el filtro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct InvoicePage {
    pub items: Vec<InvoiceSummaryBody>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub totals: InvoiceTotals,
}

/// Contenido de `invoice.created` e `invoice.voided`: la factura y el saldo del cliente tras el cambio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InvoiceChangedPayload {
    pub id: InvoiceId,
    pub number: i64,
    pub status: InvoiceStatus,
    pub payment_type: PaymentType,
    pub customer_id: Option<CustomerId>,
    pub total_usd_cents: Cents,
    pub total_bs_cents: Cents,
    pub balance_usd_cents: Cents,
    pub customer_balance_usd_cents: Option<Cents>,
}

/// Factura anulada: los abonos se conservan; `refund_*` es lo abonado (los Bs tal como se recibieron) y
/// `warning` avisa que se reintegre al cliente si corresponde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VoidedInvoiceBody {
    #[serde(flatten)]
    pub invoice: InvoiceDetailBody,
    pub refund_usd_cents: Cents,
    pub refund_bs_cents: Cents,
    pub warning: Option<String>,
}
