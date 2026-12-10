//! Comprobaciones de la importación de 1.x dentro de su transacción.

use serde_json::Value;
use sqlx::PgConnection;

use super::legacy_import::ImportedTotals;
use crate::scope::BusinessScope;

/// Conteos por tabla y suma de los totales de las facturas del negocio.
pub async fn totals(conn: &mut PgConnection, scope: &BusinessScope) -> Result<ImportedTotals, sqlx::Error> {
    sqlx::query_as!(
        ImportedTotals,
        r#"SELECT (SELECT count(*) FROM customers WHERE business_id = $1) AS "customers!",
                  (SELECT count(*) FROM products WHERE business_id = $1) AS "products!",
                  (SELECT count(*) FROM invoices WHERE business_id = $1) AS "invoices!",
                  (SELECT count(*) FROM invoice_items WHERE business_id = $1) AS "items!",
                  (SELECT count(*) FROM payments WHERE business_id = $1) AS "payments!",
                  (SELECT count(*) FROM stock_movements WHERE business_id = $1) AS "movements!",
                  (SELECT COALESCE(sum(total_usd_cents), 0) FROM invoices WHERE business_id = $1)::BIGINT AS "total_usd_cents!",
                  (SELECT COALESCE(sum(total_bs_cents), 0) FROM invoices WHERE business_id = $1)::BIGINT AS "total_bs_cents!""#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Cuántos productos tienen exactamente el stock esperado (`[{ id, stock }]`).
pub async fn matching_stock(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    expected: &Value,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "matching!" FROM products p
           JOIN jsonb_to_recordset($2) AS e(id UUID, stock INTEGER) ON e.id = p.id
           WHERE p.business_id = $1 AND p.stock = e.stock"#,
        scope.business_id() as _,
        expected
    )
    .fetch_one(conn)
    .await
}
