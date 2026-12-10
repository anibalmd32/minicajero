//! `POST /invoices`: registra una venta en una transacción (ver `register_sale`).

use minicajero_domain::sales::{PricedLine, SaleSnapshot, calculate_sale_snapshot};
use minicajero_domain::{Percent, Rate};
use rocket::http::Status;
use sqlx::{PgConnection, PgPool};

use super::sale_checks::{ensure_customer, ensure_stock, ensure_unchanged, no_rate_for_sale};
use super::sale_input::SaleRequest;
use super::sale_lines::SaleLine;
use super::sale_products::{SaleProducts, load_products};
use super::{changed_payload, load_invoice};
use crate::db;
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::{InvoiceStatus, PaymentType, StockReason};
use crate::repositories::invoices::{self, NewInvoice, NewItems};
use crate::repositories::{counters, settings};
use crate::scope::{BusinessScope, InvoiceId};
use crate::services::exchange_rates::current_rate;
use crate::services::stock::{StockDelta, apply_deltas};

fn too_large() -> ApiError {
    ApiError::BadRequest {
        message: "El total de la venta es demasiado grande".into(),
        details: None,
    }
}

fn snapshot_of(
    lines: &[SaleLine],
    products: &SaleProducts,
    rate: Rate,
    tax: Percent,
) -> Result<SaleSnapshot, ApiError> {
    let priced: Vec<PricedLine> = lines
        .iter()
        .map(|line| PricedLine {
            unit_price_usd_cents: products
                .get(&line.product_id)
                .map_or(0, |product| product.price_usd_cents),
            quantity: line.quantity,
        })
        .collect();
    calculate_sale_snapshot(&priced, rate, tax).map_err(|_| too_large())
}

async fn tax_percent(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Percent, ApiError> {
    let scaled = settings::find(conn, scope)
        .await?
        .map_or(0, |row| row.tax_percent_scaled);
    Percent::from_scaled(scaled).map_err(|error| ApiError::Internal(format!("IVA guardado inválido: {error}")))
}

fn header(sale: &SaleRequest, number: i64, rate: Rate, tax: Percent, snapshot: &SaleSnapshot) -> NewInvoice {
    let status = match sale.payment_type {
        PaymentType::Cash => InvoiceStatus::Paid,
        PaymentType::Credit => InvoiceStatus::Pending,
    };
    NewInvoice {
        number,
        customer_id: sale.customer_id,
        status: status.as_str(),
        payment_type: sale.payment_type.as_str(),
        rate_scaled: rate.scaled(),
        tax_percent_scaled: tax.scaled(),
        subtotal_usd_cents: snapshot.subtotal_usd_cents,
        tax_usd_cents: snapshot.tax_usd_cents,
        total_usd_cents: snapshot.total_usd_cents,
        subtotal_bs_cents: snapshot.subtotal_bs_cents,
        tax_bs_cents: snapshot.tax_bs_cents,
        total_bs_cents: snapshot.total_bs_cents,
        notes: sale.notes.clone(),
    }
}

fn items(lines: &[SaleLine], products: &SaleProducts, snapshot: &SaleSnapshot) -> NewItems {
    let mut items = NewItems::default();
    for (line, amounts) in lines.iter().zip(&snapshot.lines) {
        let name = products.get(&line.product_id).map(|product| product.name.clone());
        items.product_ids.push(line.product_id.0);
        items.product_names.push(name.unwrap_or_default());
        items
            .quantities
            .push(i32::try_from(amounts.quantity).unwrap_or(i32::MAX));
        items.unit_price_usd_cents.push(amounts.unit_price_usd_cents);
        items.unit_price_bs_cents.push(amounts.unit_price_bs_cents);
        items.line_total_usd_cents.push(amounts.line_total_usd_cents);
        items.line_total_bs_cents.push(amounts.line_total_bs_cents);
    }
    items
}

fn sale_deltas(lines: &[SaleLine], invoice_id: InvoiceId) -> Vec<StockDelta> {
    let delta = |line: &SaleLine| i32::try_from(-line.quantity).unwrap_or(i32::MIN);
    let to_delta = |line: &SaleLine| StockDelta {
        product_id: line.product_id,
        delta: delta(line),
        reason: StockReason::Sale,
        note: None,
        invoice_id: Some(invoice_id.0),
    };
    lines.iter().map(to_delta).collect()
}

/// Valida contra los datos vigentes, fija el snapshot, toma el número, guarda la factura, registra
/// `invoice.created` y descuenta el stock (un `stock.moved` por producto). Cualquier error revierte todo.
async fn register_sale(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    sale: &SaleRequest,
) -> Result<InvoiceId, ApiError> {
    ensure_customer(conn, scope, sale.customer_id).await?;
    let rate = current_rate(conn, scope).await?.ok_or_else(no_rate_for_sale)?.rate;
    let products = load_products(conn, scope, &sale.lines).await?;
    ensure_stock(&sale.lines, &products)?;
    let tax = tax_percent(conn, scope).await?;
    ensure_unchanged(sale, &products, rate, tax)?;
    let snapshot = snapshot_of(&sale.lines, &products, rate, tax)?;
    let number = counters::next_invoice_number(conn, scope).await?;
    let id = invoices::insert(conn, scope, &header(sale, number, rate, tax, &snapshot)).await?;
    invoices::insert_items(conn, scope, id, &items(&sale.lines, &products, &snapshot)).await?;
    let payload = changed_payload(conn, scope, id).await?;
    pending.record(conn, scope, Event::InvoiceCreated(payload)).await?;
    apply_deltas(conn, pending, scope, sale_deltas(&sale.lines, id)).await?;
    Ok(id)
}

/// Registra una venta de contado (`paid`) o fiada (`pending`) y responde 201 con la factura.
pub async fn create_invoice(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    sale: &SaleRequest,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let id = register_sale(&mut tx, &mut pending, scope, sale).await?;
    let invoice = load_invoice(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Created, &invoice).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
