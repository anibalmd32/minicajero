use minicajero_domain::{Percent, Rate};

use crate::dto::cents::Cents;
use crate::dto::invoices::{InvoiceCustomerSummary, InvoiceFields, InvoiceSummaryBody};
use crate::dto::numbers::{PercentValue, RateValue};
use crate::errors::ApiError;
use crate::models::{DocType, InvoiceStatus, PaymentType};
use crate::repositories::invoices::InvoiceRow;
use crate::services::customers::document_of;

fn corrupt(what: &str) -> ApiError {
    ApiError::Internal(format!("factura guardada con {what} inválido"))
}

/// Factura en la forma de la API.
pub fn to_fields(row: InvoiceRow) -> Result<InvoiceFields, ApiError> {
    Ok(InvoiceFields {
        id: row.id,
        number: row.number,
        customer_id: row.customer_id,
        status: InvoiceStatus::parse(&row.status).ok_or_else(|| corrupt("estado"))?,
        payment_type: PaymentType::parse(&row.payment_type).ok_or_else(|| corrupt("tipo de pago"))?,
        rate: RateValue(Rate::from_scaled(row.rate_scaled).map_err(|_| corrupt("tasa"))?),
        tax_percent: PercentValue(Percent::from_scaled(row.tax_percent_scaled).map_err(|_| corrupt("IVA"))?),
        subtotal_usd_cents: Cents(row.subtotal_usd_cents),
        tax_usd_cents: Cents(row.tax_usd_cents),
        total_usd_cents: Cents(row.total_usd_cents),
        subtotal_bs_cents: Cents(row.subtotal_bs_cents),
        tax_bs_cents: Cents(row.tax_bs_cents),
        total_bs_cents: Cents(row.total_bs_cents),
        notes: row.notes,
        device_id: row.device_id,
        created_at: row.created_at,
        voided_at: row.voided_at,
        void_reason: row.void_reason,
        payments_usd_cents: Cents(row.payments_usd_cents),
        payments_bs_cents: Cents(row.payments_bs_cents),
        balance_usd_cents: Cents(row.balance_usd_cents),
        items_count: row.items_count,
    })
}

fn customer_summary(row: &InvoiceRow) -> Option<InvoiceCustomerSummary> {
    let id = row.customer_id?;
    let doc_type = DocType::parse(row.customer_doc_type.as_deref()?)?;
    let first = row.customer_first_name.as_deref().unwrap_or_default();
    let last = row.customer_last_name.as_deref().unwrap_or_default();
    Some(InvoiceCustomerSummary {
        id,
        name: format!("{first} {last}").trim().to_owned(),
        document: document_of(doc_type, row.customer_doc_number.as_deref()?),
    })
}

/// Factura del listado con el cliente resumido.
pub fn to_summary(row: InvoiceRow) -> Result<InvoiceSummaryBody, ApiError> {
    let customer = customer_summary(&row);
    Ok(InvoiceSummaryBody {
        invoice: to_fields(row)?,
        customer,
    })
}
