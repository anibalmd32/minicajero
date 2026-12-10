//! Cifras del panel de inicio. Los días son los del calendario local del negocio (`businesses.timezone`).

mod debts;

use sqlx::PgConnection;
use time::{Date, OffsetDateTime};

pub use debts::{DebtorRow, ReceivablesRow, receivables, top_debtors};

use crate::scope::BusinessScope;

/// Ventas no anuladas de un día local.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailySalesRow {
    pub day: Date,
    pub invoices: i64,
    pub total_usd_cents: i64,
    pub total_bs_cents: i64,
}

/// Productos activos con stock bajo y, entre ellos, los agotados; y cuántos registros tiene el negocio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountsRow {
    pub low_stock: i64,
    pub out_of_stock: i64,
    pub products: i64,
    pub customers: i64,
    pub invoices: i64,
}

/// Ventas no anuladas creadas en `[from, until)`, agrupadas por día local; solo los días con ventas.
pub async fn daily_sales(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    from: OffsetDateTime,
    until: OffsetDateTime,
) -> Result<Vec<DailySalesRow>, sqlx::Error> {
    sqlx::query_as!(
        DailySalesRow,
        r#"SELECT (i.created_at AT TIME ZONE b.timezone)::DATE AS "day!", count(*) AS "invoices!",
                  sum(i.total_usd_cents)::BIGINT AS "total_usd_cents!", sum(i.total_bs_cents)::BIGINT AS "total_bs_cents!"
           FROM invoices i JOIN businesses b ON b.id = i.business_id
           WHERE i.business_id = $1 AND i.status <> 'void' AND i.created_at >= $2 AND i.created_at < $3
           GROUP BY 1 ORDER BY 1"#,
        scope.business_id() as _,
        from,
        until
    )
    .fetch_all(conn)
    .await
}

/// Alertas de stock con el umbral del negocio y conteos de productos, clientes y facturas.
pub async fn counts(conn: &mut PgConnection, scope: &BusinessScope) -> Result<CountsRow, sqlx::Error> {
    sqlx::query_as!(
        CountsRow,
        r#"SELECT count(*) FILTER (WHERE p.active AND p.stock <= b.low_stock_threshold) AS "low_stock!",
                  count(*) FILTER (WHERE p.active AND p.stock <= b.low_stock_threshold AND p.stock = 0) AS "out_of_stock!",
                  count(p.id) AS "products!",
                  (SELECT count(*) FROM customers c WHERE c.business_id = $1) AS "customers!",
                  (SELECT count(*) FROM invoices i WHERE i.business_id = $1) AS "invoices!"
           FROM businesses b LEFT JOIN products p ON p.business_id = b.id
           WHERE b.id = $1"#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}
