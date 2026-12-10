use serde::Serialize;
use time::OffsetDateTime;
use ts_rs::TS;

use super::cents::Cents;
use super::exchange_rates::ExchangeRateOverview;
use super::invoices::InvoiceSummaryBody;
use crate::scope::CustomerId;

/// Ventas no anuladas de un periodo con los montos fijados al vender.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SalesTotals {
    pub invoices: i64,
    pub total_usd_cents: Cents,
    pub total_bs_cents: Cents,
}

/// Ventas de un día local (`AAAA-MM-DD`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DailySales {
    pub date: String,
    #[serde(flatten)]
    pub totals: SalesTotals,
}

/// Lo que falta por hacer en la primera ejecución.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DashboardSetup {
    pub products: i64,
    pub customers: i64,
    pub invoices: i64,
    pub business_configured: bool,
    pub has_rate: bool,
}

/// Total por cobrar en USD y su equivalente en Bs a la tasa vigente (`null` sin tasa).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DashboardReceivables {
    pub total_usd_cents: Cents,
    pub total_bs_cents: Option<Cents>,
    pub debtors: i64,
    pub pending_invoices: i64,
}

/// Cliente con deuda pendiente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DashboardDebtor {
    pub id: CustomerId,
    pub name: String,
    pub document: String,
    pub balance_usd_cents: Cents,
    pub balance_bs_cents: Option<Cents>,
    pub pending_invoices: i64,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub oldest_pending_at: OffsetDateTime,
}

/// Productos activos con stock bajo según el umbral del negocio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DashboardStock {
    pub threshold: i32,
    pub low_stock: i64,
    pub out_of_stock: i64,
}

/// Panel de inicio. «Hoy» y «mes» son del calendario local del negocio. `last_event_seq` es el último evento del
/// negocio al leer: el cliente escucha el WebSocket desde ahí.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Dashboard {
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub generated_at: OffsetDateTime,
    pub today: String,
    pub month_start: String,
    pub exchange_rate: ExchangeRateOverview,
    pub setup: DashboardSetup,
    pub sales_today: SalesTotals,
    pub sales_month: SalesTotals,
    pub sales_recent_days: Vec<DailySales>,
    pub receivables: DashboardReceivables,
    pub stock: DashboardStock,
    pub recent_invoices: Vec<InvoiceSummaryBody>,
    pub top_debtors: Vec<DashboardDebtor>,
    pub last_event_seq: i64,
}
