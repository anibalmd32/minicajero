//! Deudas del negocio: saldo de las facturas fiadas pendientes y clientes con más deuda.

use sqlx::PgConnection;
use time::OffsetDateTime;

use crate::scope::{BusinessScope, CustomerId};

/// Total por cobrar, con cuántos clientes y facturas lo componen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceivablesRow {
    pub total_usd_cents: i64,
    pub debtors: i64,
    pub pending_invoices: i64,
}

/// Cliente con saldo pendiente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebtorRow {
    pub id: CustomerId,
    pub first_name: String,
    pub last_name: String,
    pub doc_type: String,
    pub doc_number: String,
    pub balance_usd_cents: i64,
    pub pending_invoices: i64,
    pub oldest_pending_at: OffsetDateTime,
}

/// Saldo de todas las facturas fiadas pendientes.
pub async fn receivables(conn: &mut PgConnection, scope: &BusinessScope) -> Result<ReceivablesRow, sqlx::Error> {
    sqlx::query_as!(
        ReceivablesRow,
        r#"SELECT COALESCE(sum(s.balance_usd_cents), 0)::BIGINT AS "total_usd_cents!",
                  count(DISTINCT s.customer_id) FILTER (WHERE s.balance_usd_cents > 0) AS "debtors!",
                  count(*) FILTER (WHERE s.balance_usd_cents > 0) AS "pending_invoices!"
           FROM invoice_summaries s
           WHERE s.business_id = $1 AND s.status = 'pending' AND s.customer_id IS NOT NULL"#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Los `limit` clientes con más saldo (a igual saldo, el de deuda más antigua primero).
pub async fn top_debtors(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    limit: i64,
) -> Result<Vec<DebtorRow>, sqlx::Error> {
    sqlx::query_as!(
        DebtorRow,
        r#"SELECT c.id AS "id: CustomerId", c.first_name, c.last_name, c.doc_type, c.doc_number,
                  d.balance AS "balance_usd_cents!", d.pending AS "pending_invoices!", d.oldest AS "oldest_pending_at!"
           FROM (SELECT s.customer_id, sum(s.balance_usd_cents)::BIGINT AS balance, count(*) AS pending,
                        min(s.created_at) AS oldest
                 FROM invoice_summaries s
                 WHERE s.business_id = $1 AND s.status = 'pending' AND s.balance_usd_cents > 0
                 GROUP BY s.customer_id) d
           JOIN customers c ON c.business_id = $1 AND c.id = d.customer_id
           ORDER BY d.balance DESC, d.oldest, c.id LIMIT $2"#,
        scope.business_id() as _,
        limit
    )
    .fetch_all(conn)
    .await
}
