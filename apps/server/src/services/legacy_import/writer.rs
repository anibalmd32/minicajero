//! Escritura del plan en la transacción de la importación, por lotes, y comprobación final contra el origen.

use std::str::FromStr;

use minicajero_domain::Percent;
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::model::LegacyData;
use super::plan::ImportPlan;
use crate::dto::imports::ImportSummary;
use crate::errors::ApiError;
use crate::repositories::legacy_import::{self as rows, ImportedTotals};
use crate::repositories::{legacy_import_checks, settings, stock};
use crate::scope::BusinessScope;

const BATCH_ROWS: usize = 1000;

fn mismatch(what: &str) -> ApiError {
    ApiError::BadRequest {
        message: format!("El respaldo no se pudo importar: {what} no coincide con el origen. No se guardó nada."),
        details: None,
    }
}

fn count(rows: &[Value]) -> i64 {
    i64::try_from(rows.len()).unwrap_or(i64::MAX)
}

async fn settings_from(conn: &mut PgConnection, scope: &BusinessScope, data: &LegacyData) -> Result<(), ApiError> {
    let Some(mut row) = settings::find(conn, scope).await? else {
        return Err(ApiError::NotFound("El negocio no existe".into()));
    };
    let legacy = &data.settings;
    let optional = |text: &str| Some(text.trim().to_owned()).filter(|text| !text.is_empty());
    row.name = optional(&legacy.business_name).unwrap_or(row.name);
    (row.rif, row.address, row.phone) = (
        optional(&legacy.rif),
        optional(&legacy.address),
        optional(&legacy.phone),
    );
    row.tax_percent_scaled = Percent::from_str(&legacy.tax_percent).map_or(0, Percent::scaled);
    row.display_currency = if legacy.display_currency == "VES" { "VES" } else { "USD" }.to_owned();
    row.low_stock_threshold = legacy.low_stock_threshold.clamp(0, 1_000_000);
    Ok(settings::update(conn, scope, &row).await?)
}

/// Inserta las filas en lotes de 1000 (cada sentencia queda lejos del tiempo máximo de 15 s).
pub async fn write_plan(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &LegacyData,
    plan: &ImportPlan,
) -> Result<(), ApiError> {
    settings_from(conn, scope, data).await?;
    for batch in plan.customers.chunks(BATCH_ROWS) {
        rows::insert_customers(conn, scope, &json!(batch)).await?;
    }
    for batch in plan.products.chunks(BATCH_ROWS) {
        rows::insert_products(conn, scope, &json!(batch)).await?;
    }
    for batch in plan.stocks.chunks(BATCH_ROWS) {
        stock::set_imported(conn, scope, &json!(batch)).await?;
    }
    for batch in plan.invoices.chunks(BATCH_ROWS) {
        rows::insert_invoices(conn, scope, &json!(batch)).await?;
    }
    for batch in plan.items.chunks(BATCH_ROWS) {
        rows::insert_items(conn, scope, &json!(batch)).await?;
    }
    for batch in plan.payments.chunks(BATCH_ROWS) {
        rows::insert_payments(conn, scope, &json!(batch)).await?;
    }
    for batch in plan.movements.chunks(BATCH_ROWS) {
        rows::insert_movements(conn, scope, &json!(batch)).await?;
    }
    Ok(rows::set_invoice_counter(conn, scope, plan.last_invoice_number).await?)
}

fn expected(data: &LegacyData, plan: &ImportPlan) -> ImportedTotals {
    ImportedTotals {
        customers: count(&plan.customers),
        products: count(&plan.products),
        invoices: count(&plan.invoices),
        items: count(&plan.items),
        payments: count(&plan.payments),
        movements: count(&plan.movements),
        total_usd_cents: data.invoices.iter().map(|invoice| invoice.amounts[2]).sum(),
        total_bs_cents: data.invoices.iter().map(|invoice| invoice.amounts[5]).sum(),
    }
}

/// Conteos, suma de totales y stock de cada producto iguales al origen; si algo difiere, 400 y se revierte.
pub async fn verify(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &LegacyData,
    plan: &ImportPlan,
) -> Result<ImportSummary, ApiError> {
    let imported = legacy_import_checks::totals(conn, scope).await?;
    if imported != expected(data, plan) {
        tracing::error!(imported = ?imported, "la importación no cuadra con el origen");
        return Err(mismatch("el conteo o la suma de las facturas"));
    }
    if legacy_import_checks::matching_stock(conn, scope, &json!(plan.stocks)).await? != count(&plan.stocks) {
        return Err(mismatch("el stock de los productos"));
    }
    Ok(ImportSummary {
        customers: imported.customers,
        products: imported.products,
        invoices: imported.invoices,
        invoice_items: imported.items,
        payments: imported.payments,
        stock_movements: imported.movements,
    })
}
