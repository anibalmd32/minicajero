//! `GET /customers/:id/statement`: resumen, facturas pendientes y movimientos, leídos en una sola foto.

use minicajero_domain::Rate;
use sqlx::PgPool;
use time::OffsetDateTime;

use super::statement_entries::build_entries;
use crate::db;
use crate::dto::cents::Cents;
use crate::dto::customers::CustomerBody;
use crate::dto::numbers::RateValue;
use crate::dto::statement::{CustomerStatement, PendingInvoiceBody, StatementSummary};
use crate::errors::ApiError;
use crate::repositories::payments::{self, PendingRow, StatementInvoiceRow, StatementPaymentRow};
use crate::repositories::snapshots;
use crate::scope::{BusinessScope, CustomerId};
use crate::services::customers::load_customer;

fn pending_body(row: &PendingRow) -> Result<PendingInvoiceBody, ApiError> {
    let rate = Rate::from_scaled(row.rate_scaled).map_err(|_| ApiError::Internal("tasa guardada inválida".into()))?;
    Ok(PendingInvoiceBody {
        id: row.id,
        number: row.number,
        created_at: row.created_at,
        total_usd_cents: Cents(row.total_usd_cents),
        total_bs_cents: Cents(row.total_bs_cents),
        rate: RateValue(rate),
        payments_usd_cents: Cents(row.payments_usd_cents),
        payments_bs_cents: Cents(row.payments_bs_cents),
        balance_usd_cents: Cents(row.balance_usd_cents),
    })
}

fn summary(
    customer: &CustomerBody,
    invoices: &[StatementInvoiceRow],
    payments: &[StatementPaymentRow],
    pending: &[PendingRow],
) -> StatementSummary {
    let active: Vec<&StatementInvoiceRow> = invoices.iter().filter(|invoice| invoice.status != "void").collect();
    let sales = |kind: &str| {
        active
            .iter()
            .filter(|i| i.payment_type == kind)
            .map(|i| i.total_usd_cents)
            .sum::<i64>()
    };
    let counted = payments.iter().filter(|payment| payment.invoice_status != "void");
    let (usd, bs) = counted.fold((0, 0), |(usd, bs), row| {
        (usd + row.payment.amount_usd_cents, bs + row.payment.amount_bs_cents)
    });
    StatementSummary {
        balance_usd_cents: customer.balance_usd_cents,
        credit_sales_usd_cents: Cents(sales("credit")),
        cash_sales_usd_cents: Cents(sales("cash")),
        payments_usd_cents: Cents(usd),
        payments_bs_cents: Cents(bs),
        invoices: i64::try_from(active.len()).unwrap_or(i64::MAX),
        pending_invoices: i64::try_from(pending.len()).unwrap_or(i64::MAX),
        oldest_pending_at: pending.first().map(|invoice| invoice.created_at),
    }
}

/// Estado de cuenta del cliente; 404 si no es del negocio.
pub async fn customer_statement(
    pool: &PgPool,
    scope: &BusinessScope,
    id: CustomerId,
) -> Result<CustomerStatement, ApiError> {
    let mut tx = db::begin(pool).await?;
    snapshots::read_only_snapshot(&mut tx).await?;
    let customer = load_customer(&mut tx, scope, id).await?;
    let invoices = payments::list_statement_invoices(&mut tx, scope, id).await?;
    let paid = payments::list_statement_payments(&mut tx, scope, id).await?;
    let pending = payments::list_pending(&mut tx, scope, id).await?;
    db::commit(tx).await?;
    Ok(CustomerStatement {
        summary: summary(&customer, &invoices, &paid, &pending),
        pending_invoices: pending.iter().map(pending_body).collect::<Result<_, _>>()?,
        entries: build_entries(&invoices, &paid)?,
        customer,
        generated_at: OffsetDateTime::now_utc(),
    })
}
