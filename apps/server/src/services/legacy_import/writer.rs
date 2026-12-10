//! Escritura del plan en la transacción de la importación, por lotes, y comprobación final contra el origen.

use std::str::FromStr;

use minicajero_domain::Percent;
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::model::LegacyData;
use super::plan::ImportPlan;
use crate::dto::imports::ImportSummary;
use crate::errors::{ApiError, is_rejected_data};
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

/// Un dato del respaldo que PostgreSQL rechaza (clases 22 y 23 de SQLSTATE) es un 400; lo demás, un error interno.
fn import_error(error: sqlx::Error) -> ApiError {
    if !is_rejected_data(&error) {
        return error.into();
    }
    tracing::warn!(cause = %error, "el respaldo de 1.x no cumple las reglas de la versión 2");
    let message = "El respaldo tiene datos que no cumplen las reglas de MiniCajero 2. No se guardó nada.".into();
    ApiError::BadRequest { message, details: None }
}

fn saturating_total(data: &LegacyData, amount: usize) -> i64 {
    data.invoices
        .iter()
        .fold(0_i64, |total, invoice| total.saturating_add(invoice.amounts[amount]))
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
    settings::update(conn, scope, &row).await.map_err(import_error)
}

async fn insert_rows(conn: &mut PgConnection, scope: &BusinessScope, plan: &ImportPlan) -> Result<(), sqlx::Error> {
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
    rows::set_invoice_counter(conn, scope, plan.last_invoice_number).await
}

/// Inserta las filas en lotes de 1000 (cada sentencia queda lejos del tiempo máximo de 15 s). Un dato que
/// PostgreSQL rechaza responde 400 y revierte todo.
pub async fn write_plan(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &LegacyData,
    plan: &ImportPlan,
) -> Result<(), ApiError> {
    settings_from(conn, scope, data).await?;
    insert_rows(conn, scope, plan).await.map_err(import_error)
}

fn expected(data: &LegacyData, plan: &ImportPlan) -> ImportedTotals {
    ImportedTotals {
        customers: count(&plan.customers),
        products: count(&plan.products),
        invoices: count(&plan.invoices),
        items: count(&plan.items),
        payments: count(&plan.payments),
        movements: count(&plan.movements),
        total_usd_cents: saturating_total(data, 2),
        total_bs_cents: saturating_total(data, 5),
    }
}

/// Conteos, suma de totales y stock de cada producto iguales al origen; si algo difiere, 400 y se revierte.
pub async fn verify(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    data: &LegacyData,
    plan: &ImportPlan,
) -> Result<ImportSummary, ApiError> {
    let imported = legacy_import_checks::totals(conn, scope).await.map_err(import_error)?;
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
