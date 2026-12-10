use sqlx::PgConnection;

use crate::scope::{BusinessScope, CustomerId, InvoiceId};

/// Cabecera de una factura nueva con su snapshot de montos. La tasa va escalada por 10 000 y el IVA por 100.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInvoice {
    pub number: i64,
    pub customer_id: Option<CustomerId>,
    pub status: &'static str,
    pub payment_type: &'static str,
    pub rate_scaled: i64,
    pub tax_percent_scaled: i64,
    pub subtotal_usd_cents: i64,
    pub tax_usd_cents: i64,
    pub total_usd_cents: i64,
    pub subtotal_bs_cents: i64,
    pub tax_bs_cents: i64,
    pub total_bs_cents: i64,
    pub notes: Option<String>,
}

/// Inserta la cabecera a nombre del dispositivo del alcance y devuelve su id.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    invoice: &NewInvoice,
) -> Result<InvoiceId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO invoices (business_id, number, customer_id, status, payment_type, rate, tax_percent,
                                 subtotal_usd_cents, tax_usd_cents, total_usd_cents, subtotal_bs_cents, tax_bs_cents,
                                 total_bs_cents, notes, device_id)
           VALUES ($1, $2, $3, $4, $5, $6::BIGINT / 10000.0, $7::BIGINT / 100.0, $8, $9, $10, $11, $12, $13, $14, $15)
           RETURNING id AS "id: InvoiceId""#,
        scope.business_id() as _,
        invoice.number,
        invoice.customer_id as Option<CustomerId>,
        invoice.status,
        invoice.payment_type,
        invoice.rate_scaled,
        invoice.tax_percent_scaled,
        invoice.subtotal_usd_cents,
        invoice.tax_usd_cents,
        invoice.total_usd_cents,
        invoice.subtotal_bs_cents,
        invoice.tax_bs_cents,
        invoice.total_bs_cents,
        invoice.notes,
        scope.device_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Anula la factura si aún no lo está. `false` si ya estaba anulada o no es del negocio.
pub async fn mark_void(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
    reason: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE invoices SET status = 'void', voided_at = clock_timestamp(), void_reason = $3
         WHERE business_id = $1 AND id = $2 AND status <> 'void'",
        scope.business_id() as _,
        id as _,
        reason
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Bloquea las facturas hasta el fin de la transacción, en orden de `id`.
pub async fn lock(conn: &mut PgConnection, scope: &BusinessScope, ids: &[uuid::Uuid]) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "SELECT id FROM invoices WHERE business_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE",
        scope.business_id() as _,
        ids
    )
    .fetch_all(conn)
    .await?;
    Ok(())
}

/// Cambia una factura fiada entre `pending` y `paid` (nunca toca las anuladas).
pub async fn set_credit_status(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE invoices SET status = $3 WHERE business_id = $1 AND id = $2 AND payment_type = 'credit' AND status <> 'void'",
        scope.business_id() as _,
        id as _,
        status
    )
    .execute(conn)
    .await?;
    Ok(())
}
