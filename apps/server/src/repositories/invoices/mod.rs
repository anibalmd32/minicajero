//! Facturas del negocio. Se leen de la vista `invoice_summaries`, que añade lo abonado, el saldo, las líneas y
//! los datos básicos del cliente.

mod items;
mod search;
mod writes;

use sqlx::PgConnection;
use time::OffsetDateTime;

pub use items::{ItemRow, NewItems, insert_items, list_items};
pub use search::{InvoiceFilter, TotalsRow, list_ids, totals};
pub use writes::{NewInvoice, insert, lock, mark_void, set_credit_status};

use crate::scope::{BusinessScope, CustomerId, DeviceId, InvoiceId};

/// Factura leída con lo abonado, su saldo y el cliente resumido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceRow {
    pub id: InvoiceId,
    pub number: i64,
    pub customer_id: Option<CustomerId>,
    pub status: String,
    pub payment_type: String,
    pub rate_scaled: i64,
    pub tax_percent_scaled: i64,
    pub subtotal_usd_cents: i64,
    pub tax_usd_cents: i64,
    pub total_usd_cents: i64,
    pub subtotal_bs_cents: i64,
    pub tax_bs_cents: i64,
    pub total_bs_cents: i64,
    pub notes: Option<String>,
    pub device_id: Option<DeviceId>,
    pub created_at: OffsetDateTime,
    pub voided_at: Option<OffsetDateTime>,
    pub void_reason: Option<String>,
    pub payments_usd_cents: i64,
    pub payments_bs_cents: i64,
    pub balance_usd_cents: i64,
    pub items_count: i64,
    pub customer_first_name: Option<String>,
    pub customer_last_name: Option<String>,
    pub customer_doc_type: Option<String>,
    pub customer_doc_number: Option<String>,
}

/// Factura por id.
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
) -> Result<Option<InvoiceRow>, sqlx::Error> {
    Ok(find_many(conn, scope, &[id.0]).await?.pop())
}

/// Facturas con esos ids (las que no son del negocio se omiten), sin un orden concreto.
pub async fn find_many(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    ids: &[uuid::Uuid],
) -> Result<Vec<InvoiceRow>, sqlx::Error> {
    sqlx::query_as!(
        InvoiceRow,
        r#"SELECT s.id AS "id!: InvoiceId", s.number AS "number!", s.customer_id AS "customer_id: CustomerId",
                  s.status AS "status!", s.payment_type AS "payment_type!", s.rate_scaled AS "rate_scaled!",
                  s.tax_percent_scaled AS "tax_percent_scaled!", s.subtotal_usd_cents AS "subtotal_usd_cents!",
                  s.tax_usd_cents AS "tax_usd_cents!", s.total_usd_cents AS "total_usd_cents!",
                  s.subtotal_bs_cents AS "subtotal_bs_cents!", s.tax_bs_cents AS "tax_bs_cents!",
                  s.total_bs_cents AS "total_bs_cents!", s.notes, s.device_id AS "device_id: DeviceId",
                  s.created_at AS "created_at!", s.voided_at, s.void_reason,
                  s.payments_usd_cents AS "payments_usd_cents!", s.payments_bs_cents AS "payments_bs_cents!",
                  s.balance_usd_cents AS "balance_usd_cents!", s.items_count AS "items_count!",
                  s.customer_first_name, s.customer_last_name, s.customer_doc_type, s.customer_doc_number
           FROM invoice_summaries s WHERE s.business_id = $1 AND s.id = ANY($2)"#,
        scope.business_id() as _,
        ids
    )
    .fetch_all(conn)
    .await
}
