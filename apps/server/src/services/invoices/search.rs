use sqlx::PgPool;

use super::fields::to_summary;
use super::filter::{InvoiceQuery, parse_invoice_filter};
use crate::db;
use crate::dto::cents::Cents;
use crate::dto::invoices::{InvoicePage, InvoiceSummaryBody, InvoiceTotals};
use crate::errors::ApiError;
use crate::repositories::invoices::{self, InvoiceRow, TotalsRow};
use crate::repositories::snapshots;
use crate::scope::{BusinessScope, InvoiceId};
use crate::services::pagination::Pagination;

fn totals_body(row: &TotalsRow) -> InvoiceTotals {
    InvoiceTotals {
        invoices: row.invoices,
        voided: row.voided,
        subtotal_usd_cents: Cents(row.subtotal_usd_cents),
        tax_usd_cents: Cents(row.tax_usd_cents),
        total_usd_cents: Cents(row.total_usd_cents),
        subtotal_bs_cents: Cents(row.subtotal_bs_cents),
        tax_bs_cents: Cents(row.tax_bs_cents),
        total_bs_cents: Cents(row.total_bs_cents),
        payments_usd_cents: Cents(row.payments_usd_cents),
        collected_usd_cents: Cents(row.collected_usd_cents),
        balance_usd_cents: Cents(row.balance_usd_cents),
    }
}

fn in_order(ids: &[InvoiceId], mut rows: Vec<InvoiceRow>) -> Result<Vec<InvoiceSummaryBody>, ApiError> {
    rows.sort_by_key(|row| ids.iter().position(|id| *id == row.id));
    rows.into_iter().map(to_summary).collect()
}

/// Página de facturas filtrada, con los totales de todas las que cumplen el filtro, leída en una sola foto.
pub async fn search_invoices(
    pool: &PgPool,
    scope: &BusinessScope,
    query: &InvoiceQuery<'_>,
    page: Pagination,
) -> Result<InvoicePage, ApiError> {
    let filter = parse_invoice_filter(query)?;
    let mut tx = db::begin(pool).await?;
    snapshots::read_only_snapshot(&mut tx).await?;
    let ids = invoices::list_ids(&mut tx, scope, &filter, (page.limit, page.offset)).await?;
    let raw: Vec<uuid::Uuid> = ids.iter().map(|id| id.0).collect();
    let rows = invoices::find_many(&mut tx, scope, &raw).await?;
    let totals = invoices::totals(&mut tx, scope, &filter).await?;
    db::commit(tx).await?;
    Ok(InvoicePage {
        items: in_order(&ids, rows)?,
        total: totals.matched,
        limit: page.limit,
        offset: page.offset,
        totals: totals_body(&totals),
    })
}

/// Últimas `limit` facturas (de cualquier estado), de la más reciente a la más antigua.
pub async fn recent_invoices(
    conn: &mut sqlx::PgConnection,
    scope: &BusinessScope,
    limit: i64,
) -> Result<Vec<InvoiceSummaryBody>, ApiError> {
    let filter = parse_invoice_filter(&InvoiceQuery::default())?;
    let ids = invoices::list_ids(conn, scope, &filter, (limit, 0)).await?;
    let raw: Vec<uuid::Uuid> = ids.iter().map(|id| id.0).collect();
    let rows = invoices::find_many(conn, scope, &raw).await?;
    in_order(&ids, rows)
}
