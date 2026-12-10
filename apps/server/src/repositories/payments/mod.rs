//! Abonos a facturas fiadas. La tasa va escalada por 10 000.

mod statement;

use sqlx::PgConnection;
use time::OffsetDateTime;

pub use statement::{
    PendingRow, StatementInvoiceRow, StatementPaymentRow, list_pending, list_statement_invoices,
    list_statement_payments,
};

use crate::scope::{BusinessScope, DeviceId, InvoiceId, PaymentId};

/// Abono guardado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRow {
    pub id: PaymentId,
    pub invoice_id: InvoiceId,
    pub amount_usd_cents: i64,
    pub amount_bs_cents: i64,
    pub currency: String,
    pub rate_scaled: i64,
    pub notes: Option<String>,
    pub device_id: Option<DeviceId>,
    pub created_at: OffsetDateTime,
}

/// Abono nuevo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPayment<'a> {
    pub invoice_id: InvoiceId,
    pub amount_usd_cents: i64,
    pub amount_bs_cents: i64,
    pub currency: &'a str,
    pub rate_scaled: i64,
    pub notes: Option<&'a str>,
}

/// Inserta un abono a nombre del dispositivo del alcance y devuelve su id.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    payment: &NewPayment<'_>,
) -> Result<PaymentId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO payments (business_id, invoice_id, amount_usd_cents, amount_bs_cents, currency, rate, notes, device_id)
           VALUES ($1, $2, $3, $4, $5, $6::BIGINT / 10000.0, $7, $8) RETURNING id AS "id: PaymentId""#,
        scope.business_id() as _,
        payment.invoice_id as _,
        payment.amount_usd_cents,
        payment.amount_bs_cents,
        payment.currency,
        payment.rate_scaled,
        payment.notes,
        scope.device_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Abonos con esos ids, o de esa factura si `invoice` no es `None`, del más antiguo al más reciente.
pub async fn list(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    ids: &[uuid::Uuid],
    invoice: Option<InvoiceId>,
) -> Result<Vec<PaymentRow>, sqlx::Error> {
    sqlx::query_as!(
        PaymentRow,
        r#"SELECT id AS "id: PaymentId", invoice_id AS "invoice_id: InvoiceId", amount_usd_cents, amount_bs_cents,
                  currency, (rate * 10000)::BIGINT AS "rate_scaled!", notes, device_id AS "device_id: DeviceId", created_at
           FROM payments
           WHERE business_id = $1 AND (id = ANY($2) OR invoice_id = $3) ORDER BY created_at, id"#,
        scope.business_id() as _,
        ids,
        invoice as Option<InvoiceId>
    )
    .fetch_all(conn)
    .await
}

/// Abono por id.
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: PaymentId,
) -> Result<Option<PaymentRow>, sqlx::Error> {
    Ok(list(conn, scope, &[id.0], None).await?.pop())
}

/// Elimina un abono. `false` si no existía.
pub async fn delete(conn: &mut PgConnection, scope: &BusinessScope, id: PaymentId) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM payments WHERE business_id = $1 AND id = $2",
        scope.business_id() as _,
        id as _
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}
