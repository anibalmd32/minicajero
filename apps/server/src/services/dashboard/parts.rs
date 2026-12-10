//! Partes del panel: ventas por día, deudas, configuración inicial y stock.

use minicajero_domain::Rate;
use minicajero_domain::dates::{local_day_end_utc, local_day_start_utc};
use minicajero_domain::money::{UsdCents, usd_to_bs};
use sqlx::PgConnection;
use time::Date;

use super::series::{RECENT_SALES_DAYS, fill_daily_sales, recent_local_dates, sum_days};
use crate::dto::cents::Cents;
use crate::dto::dashboard::{
    DailySales, DashboardDebtor, DashboardReceivables, DashboardSetup, DashboardStock, SalesTotals,
};
use crate::errors::ApiError;
use crate::models::DocType;
use crate::repositories::dashboard::{self, CountsRow, DebtorRow};
use crate::repositories::settings;
use crate::scope::BusinessScope;
use crate::services::customers::document_of;

/// Deudores que muestra el panel.
pub const TOP_DEBTORS_LIMIT: i64 = 5;

fn to_bs(usd: i64, rate: Option<Rate>) -> Option<Cents> {
    rate.and_then(|rate| usd_to_bs(UsdCents(usd), rate).ok())
        .map(|bs| Cents(bs.0))
}

fn debtor(row: DebtorRow, rate: Option<Rate>) -> DashboardDebtor {
    let doc_type = DocType::parse(&row.doc_type).unwrap_or(DocType::V);
    DashboardDebtor {
        id: row.id,
        name: format!("{} {}", row.first_name, row.last_name),
        document: document_of(doc_type, &row.doc_number),
        balance_bs_cents: to_bs(row.balance_usd_cents, rate),
        balance_usd_cents: Cents(row.balance_usd_cents),
        pending_invoices: row.pending_invoices,
        oldest_pending_at: row.oldest_pending_at,
    }
}

pub fn setup(counts: &CountsRow, business_name: &str, has_rate: bool) -> DashboardSetup {
    DashboardSetup {
        products: counts.products,
        customers: counts.customers,
        invoices: counts.invoices,
        business_configured: !business_name.trim().is_empty(),
        has_rate,
    }
}

pub struct Sales {
    pub today: SalesTotals,
    pub month: SalesTotals,
    pub recent: Vec<DailySales>,
}

pub async fn sales(conn: &mut PgConnection, scope: &BusinessScope, today: Date) -> Result<(Date, Sales), ApiError> {
    let month_start = today.replace_day(1).unwrap_or(today);
    let dates = recent_local_dates(today, RECENT_SALES_DAYS);
    let first = dates.first().copied().unwrap_or(today).min(month_start);
    let days = dashboard::daily_sales(conn, scope, local_day_start_utc(first), local_day_end_utc(today)).await?;
    let month = sum_days(&days, month_start, today);
    let recent = fill_daily_sales(&dates, &days);
    Ok((
        today,
        Sales {
            today: sum_days(&days, today, today),
            month,
            recent,
        },
    ))
}

pub async fn receivables(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    rate: Option<Rate>,
) -> Result<DashboardReceivables, ApiError> {
    let row = dashboard::receivables(conn, scope).await?;
    Ok(DashboardReceivables {
        total_bs_cents: to_bs(row.total_usd_cents, rate),
        total_usd_cents: Cents(row.total_usd_cents),
        debtors: row.debtors,
        pending_invoices: row.pending_invoices,
    })
}

pub async fn debtors(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    rate: Option<Rate>,
) -> Result<Vec<DashboardDebtor>, ApiError> {
    let rows = dashboard::top_debtors(conn, scope, TOP_DEBTORS_LIMIT).await?;
    Ok(rows.into_iter().map(|row| debtor(row, rate)).collect())
}

/// Configuración inicial y alertas de stock.
pub async fn setup_and_stock(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    has_rate: bool,
) -> Result<(DashboardSetup, DashboardStock), ApiError> {
    let settings = settings::find(conn, scope)
        .await?
        .ok_or_else(|| ApiError::NotFound("El negocio no existe".into()))?;
    let counts = dashboard::counts(conn, scope).await?;
    let stock = DashboardStock {
        threshold: settings.low_stock_threshold,
        low_stock: counts.low_stock,
        out_of_stock: counts.out_of_stock,
    };
    Ok((setup(&counts, &settings.name, has_rate), stock))
}
