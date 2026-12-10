//! `GET /dashboard`, igual al panel de 1.x, leído en una sola foto de la base.

mod parts;
mod series;

use minicajero_domain::dates::{format_date, to_local_date};
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;

use parts::{debtors, receivables, sales, setup_and_stock};
pub use series::{RECENT_SALES_DAYS, fill_daily_sales, recent_local_dates, sum_days};

use crate::db;
use crate::dto::dashboard::Dashboard;
use crate::errors::ApiError;
use crate::repositories::{business_events, snapshots};
use crate::scope::BusinessScope;
use crate::services::exchange_rates::{RateSyncer, overview};
use crate::services::invoices::recent_invoices;

/// Facturas recientes que muestra el panel.
pub const RECENT_INVOICES_LIMIT: i64 = 8;

async fn read(
    conn: &mut PgConnection,
    syncer: &RateSyncer,
    scope: &BusinessScope,
    now: OffsetDateTime,
) -> Result<Dashboard, ApiError> {
    let (today, sales) = sales(conn, scope, to_local_date(now)).await?;
    let exchange_rate = overview(conn, syncer, scope).await?;
    let rate = exchange_rate.current.rate.map(|rate| rate.0);
    let (setup, stock) = setup_and_stock(conn, scope, rate.is_some()).await?;
    Ok(Dashboard {
        generated_at: now,
        today: format_date(today),
        month_start: format_date(today.replace_day(1).unwrap_or(today)),
        setup,
        sales_today: sales.today,
        sales_month: sales.month,
        sales_recent_days: sales.recent,
        receivables: receivables(conn, scope, rate).await?,
        stock,
        recent_invoices: recent_invoices(conn, scope, RECENT_INVOICES_LIMIT).await?,
        top_debtors: debtors(conn, scope, rate).await?,
        last_event_seq: business_events::bounds(conn, scope).await?.0,
        exchange_rate,
    })
}

/// Panel del negocio en el instante `now`, en una transacción de solo lectura.
pub async fn get_dashboard(
    pool: &PgPool,
    syncer: &RateSyncer,
    scope: &BusinessScope,
    now: OffsetDateTime,
) -> Result<Dashboard, ApiError> {
    let mut tx = db::begin(pool).await?;
    snapshots::read_only_snapshot(&mut tx).await?;
    let dashboard = read(&mut tx, syncer, scope, now).await?;
    db::commit(tx).await?;
    Ok(dashboard)
}
