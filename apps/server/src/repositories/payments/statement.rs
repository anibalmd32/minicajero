//! Lecturas del estado de cuenta de un cliente y de sus facturas pendientes.

use sqlx::PgConnection;
use time::OffsetDateTime;

use super::PaymentRow;
use crate::scope::{BusinessScope, CustomerId, DeviceId, InvoiceId, PaymentId};

/// Factura pendiente con lo abonado y su saldo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRow {
    pub id: InvoiceId,
    pub number: i64,
    pub created_at: OffsetDateTime,
    pub total_usd_cents: i64,
    pub total_bs_cents: i64,
    pub rate_scaled: i64,
    pub payments_usd_cents: i64,
    pub payments_bs_cents: i64,
    pub balance_usd_cents: i64,
}

/// Factura del cliente en su estado de cuenta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementInvoiceRow {
    pub id: InvoiceId,
    pub number: i64,
    pub status: String,
    pub payment_type: String,
    pub rate_scaled: i64,
    pub total_usd_cents: i64,
    pub total_bs_cents: i64,
    pub created_at: OffsetDateTime,
    pub voided_at: Option<OffsetDateTime>,
}

/// Abono del cliente con el número y el estado de su factura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementPaymentRow {
    pub payment: PaymentRow,
    pub invoice_number: i64,
    pub invoice_status: String,
}

struct FlatPaymentRow {
    id: PaymentId,
    invoice_id: InvoiceId,
    amount_usd_cents: i64,
    amount_bs_cents: i64,
    currency: String,
    rate_scaled: i64,
    notes: Option<String>,
    device_id: Option<DeviceId>,
    created_at: OffsetDateTime,
    number: i64,
    status: String,
}

impl FlatPaymentRow {
    fn nest(self) -> StatementPaymentRow {
        let payment = PaymentRow {
            id: self.id,
            invoice_id: self.invoice_id,
            amount_usd_cents: self.amount_usd_cents,
            amount_bs_cents: self.amount_bs_cents,
            currency: self.currency,
            rate_scaled: self.rate_scaled,
            notes: self.notes,
            device_id: self.device_id,
            created_at: self.created_at,
        };
        StatementPaymentRow {
            payment,
            invoice_number: self.number,
            invoice_status: self.status,
        }
    }
}

/// Facturas pendientes del cliente, de la más antigua a la más reciente.
pub async fn list_pending(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    customer: CustomerId,
) -> Result<Vec<PendingRow>, sqlx::Error> {
    sqlx::query_as!(
        PendingRow,
        r#"SELECT s.id AS "id!: InvoiceId", s.number AS "number!", s.created_at AS "created_at!",
                  s.total_usd_cents AS "total_usd_cents!", s.total_bs_cents AS "total_bs_cents!",
                  s.rate_scaled AS "rate_scaled!", s.payments_usd_cents AS "payments_usd_cents!",
                  s.payments_bs_cents AS "payments_bs_cents!", s.balance_usd_cents AS "balance_usd_cents!"
           FROM invoice_summaries s WHERE s.business_id = $1 AND s.customer_id = $2 AND s.status = 'pending'
           ORDER BY s.created_at, s.id"#,
        scope.business_id() as _,
        customer as _
    )
    .fetch_all(conn)
    .await
}

/// Todas las facturas del cliente, de la más antigua a la más reciente.
pub async fn list_statement_invoices(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    customer: CustomerId,
) -> Result<Vec<StatementInvoiceRow>, sqlx::Error> {
    sqlx::query_as!(
        StatementInvoiceRow,
        r#"SELECT id AS "id: InvoiceId", number, status, payment_type, (rate * 10000)::BIGINT AS "rate_scaled!",
                  total_usd_cents, total_bs_cents, created_at, voided_at
           FROM invoices WHERE business_id = $1 AND customer_id = $2 ORDER BY created_at, id"#,
        scope.business_id() as _,
        customer as _
    )
    .fetch_all(conn)
    .await
}

/// Todos los abonos a facturas del cliente, del más antiguo al más reciente.
pub async fn list_statement_payments(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    customer: CustomerId,
) -> Result<Vec<StatementPaymentRow>, sqlx::Error> {
    let rows = sqlx::query_as!(
        FlatPaymentRow,
        r#"SELECT p.id AS "id: PaymentId", p.invoice_id AS "invoice_id: InvoiceId", p.amount_usd_cents,
                  p.amount_bs_cents, p.currency, (p.rate * 10000)::BIGINT AS "rate_scaled!", p.notes,
                  p.device_id AS "device_id: DeviceId", p.created_at, i.number, i.status
           FROM payments p JOIN invoices i ON i.business_id = p.business_id AND i.id = p.invoice_id
           WHERE p.business_id = $1 AND i.customer_id = $2 ORDER BY p.created_at, p.id"#,
        scope.business_id() as _,
        customer as _
    )
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(FlatPaymentRow::nest).collect())
}
