//! Listado de facturas con la función SQL `filtered_invoices`: los términos de búsqueda llegan como un arreglo
//! JSON (`[{ kind, num, doc_type, pattern }]`) y deben coincidir todos.

use serde_json::Value;
use sqlx::PgConnection;
use time::OffsetDateTime;

use crate::scope::{BusinessScope, CustomerId, InvoiceId};

/// Criterios del listado. Las fechas son instantes UTC: `[from, until)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceFilter {
    pub terms: Value,
    pub status: Option<String>,
    pub payment_type: Option<String>,
    pub customer_id: Option<CustomerId>,
    pub from: Option<OffsetDateTime>,
    pub until: Option<OffsetDateTime>,
}

/// Cantidad y totales de las facturas que cumplen el filtro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TotalsRow {
    pub matched: i64,
    pub invoices: i64,
    pub voided: i64,
    pub subtotal_usd_cents: i64,
    pub tax_usd_cents: i64,
    pub total_usd_cents: i64,
    pub subtotal_bs_cents: i64,
    pub tax_bs_cents: i64,
    pub total_bs_cents: i64,
    pub payments_usd_cents: i64,
    pub collected_usd_cents: i64,
    pub balance_usd_cents: i64,
}

/// Ids de una página de facturas que cumplen el filtro, de la más reciente (número mayor) a la más antigua.
pub async fn list_ids(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    filter: &InvoiceFilter,
    page: (i64, i64),
) -> Result<Vec<InvoiceId>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT s.id AS "id!: InvoiceId" FROM filtered_invoices($1, $2, $3, $4, $5, $6, $7) s
           ORDER BY s.number DESC LIMIT $8 OFFSET $9"#,
        scope.business_id() as _,
        filter.terms,
        filter.status,
        filter.payment_type,
        filter.customer_id as Option<CustomerId>,
        filter.from,
        filter.until,
        page.0,
        page.1
    )
    .fetch_all(conn)
    .await
}

/// Cantidad y totales de las facturas que cumplen el filtro; los montos y lo cobrado excluyen las anuladas.
pub async fn totals(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    filter: &InvoiceFilter,
) -> Result<TotalsRow, sqlx::Error> {
    sqlx::query_as!(
        TotalsRow,
        r#"SELECT count(*) AS "matched!", count(*) FILTER (WHERE NOT s.voided) AS "invoices!",
             count(*) FILTER (WHERE s.voided) AS "voided!",
             COALESCE(sum(s.subtotal_usd), 0)::BIGINT AS "subtotal_usd_cents!", COALESCE(sum(s.tax_usd), 0)::BIGINT AS "tax_usd_cents!",
             COALESCE(sum(s.total_usd), 0)::BIGINT AS "total_usd_cents!", COALESCE(sum(s.subtotal_bs), 0)::BIGINT AS "subtotal_bs_cents!",
             COALESCE(sum(s.tax_bs), 0)::BIGINT AS "tax_bs_cents!", COALESCE(sum(s.total_bs), 0)::BIGINT AS "total_bs_cents!",
             COALESCE(sum(s.payments_usd), 0)::BIGINT AS "payments_usd_cents!",
             COALESCE(sum(s.collected_usd), 0)::BIGINT AS "collected_usd_cents!",
             COALESCE(sum(s.balance_usd_cents), 0)::BIGINT AS "balance_usd_cents!"
           FROM filtered_invoice_amounts($1, $2, $3, $4, $5, $6, $7) s"#,
        scope.business_id() as _,
        filter.terms,
        filter.status,
        filter.payment_type,
        filter.customer_id as Option<CustomerId>,
        filter.from,
        filter.until
    )
    .fetch_one(conn)
    .await
}
