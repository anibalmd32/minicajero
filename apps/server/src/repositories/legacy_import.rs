//! Inserción por lotes de un respaldo de 1.x: cada lote llega como un arreglo JSON de objetos y se inserta en una
//! sola sentencia con `jsonb_to_recordset`. Los montos, números, tasas y fechas se copian sin recalcular.

use serde_json::Value;
use sqlx::PgConnection;

use crate::scope::BusinessScope;

/// Conteos y totales del negocio tras importar, para compararlos con el origen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportedTotals {
    pub customers: i64,
    pub products: i64,
    pub invoices: i64,
    pub items: i64,
    pub payments: i64,
    pub movements: i64,
    pub total_usd_cents: i64,
    pub total_bs_cents: i64,
}

pub async fn insert_customers(conn: &mut PgConnection, scope: &BusinessScope, rows: &Value) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO customers (id, business_id, first_name, last_name, first_name_key, last_name_key, search_text,
                                doc_type, doc_number, phone, created_at, updated_at)
         SELECT r.id, $1, r.first_name, r.last_name, r.first_name_key, r.last_name_key, r.search_text, r.doc_type,
                r.doc_number, r.phone, r.created_at, r.updated_at
         FROM jsonb_to_recordset($2) AS r(id UUID, first_name TEXT, last_name TEXT, first_name_key TEXT,
              last_name_key TEXT, search_text TEXT, doc_type TEXT, doc_number TEXT, phone TEXT, created_at TIMESTAMPTZ,
              updated_at TIMESTAMPTZ)",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_products(conn: &mut PgConnection, scope: &BusinessScope, rows: &Value) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO products (id, business_id, code, name, name_key, search_text, price_usd_cents, active, created_at,
                               updated_at)
         SELECT r.id, $1, r.code, r.name, r.name_key, r.search_text, r.price_usd_cents, r.active, r.created_at,
                r.updated_at
         FROM jsonb_to_recordset($2) AS r(id UUID, code TEXT, name TEXT, name_key TEXT, search_text TEXT,
              price_usd_cents BIGINT, active BOOLEAN, created_at TIMESTAMPTZ, updated_at TIMESTAMPTZ)",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_invoices(conn: &mut PgConnection, scope: &BusinessScope, rows: &Value) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO invoices (id, business_id, number, customer_id, status, payment_type, rate, tax_percent,
                               subtotal_usd_cents, tax_usd_cents, total_usd_cents, subtotal_bs_cents, tax_bs_cents,
                               total_bs_cents, notes, created_at, voided_at, void_reason)
         SELECT r.id, $1, r.number, r.customer_id, r.status, r.payment_type, r.rate, r.tax_percent, r.subtotal_usd,
                r.tax_usd, r.total_usd, r.subtotal_bs, r.tax_bs, r.total_bs, r.notes, r.created_at, r.voided_at, r.void_reason
         FROM jsonb_to_recordset($2) AS r(id UUID, number BIGINT, customer_id UUID, status TEXT, payment_type TEXT,
              rate NUMERIC, tax_percent NUMERIC, subtotal_usd BIGINT, tax_usd BIGINT, total_usd BIGINT, subtotal_bs BIGINT,
              tax_bs BIGINT, total_bs BIGINT, notes TEXT, created_at TIMESTAMPTZ, voided_at TIMESTAMPTZ, void_reason TEXT)",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_items(conn: &mut PgConnection, scope: &BusinessScope, rows: &Value) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO invoice_items (business_id, invoice_id, line_number, product_id, product_name, quantity,
                                    unit_price_usd_cents, unit_price_bs_cents, line_total_usd_cents, line_total_bs_cents)
         SELECT $1, r.invoice_id, r.line_number, r.product_id, r.product_name, r.quantity, r.unit_usd, r.unit_bs,
                r.line_usd, r.line_bs
         FROM jsonb_to_recordset($2) AS r(invoice_id UUID, line_number INTEGER, product_id UUID, product_name TEXT,
              quantity INTEGER, unit_usd BIGINT, unit_bs BIGINT, line_usd BIGINT, line_bs BIGINT)",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_payments(conn: &mut PgConnection, scope: &BusinessScope, rows: &Value) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO payments (business_id, invoice_id, amount_usd_cents, amount_bs_cents, currency, rate, notes, created_at)
         SELECT $1, r.invoice_id, r.amount_usd, r.amount_bs, r.currency, r.rate, r.notes, r.created_at
         FROM jsonb_to_recordset($2) AS r(invoice_id UUID, amount_usd BIGINT, amount_bs BIGINT, currency TEXT,
              rate NUMERIC, notes TEXT, created_at TIMESTAMPTZ)",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_movements(conn: &mut PgConnection, scope: &BusinessScope, rows: &Value) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO stock_movements (business_id, product_id, delta, stock_after, reason, note, invoice_id, created_at)
         SELECT $1, r.product_id, r.delta, r.stock_after, r.reason, r.note, r.invoice_id, r.created_at
         FROM jsonb_to_recordset($2) AS r(product_id UUID, delta INTEGER, stock_after INTEGER, reason TEXT, note TEXT,
              invoice_id UUID, created_at TIMESTAMPTZ)",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// El siguiente número de factura continúa desde el mayor importado.
pub async fn set_invoice_counter(conn: &mut PgConnection, scope: &BusinessScope, last: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE business_counters SET invoice_number = $2 WHERE business_id = $1",
        scope.business_id() as _,
        last
    )
    .execute(conn)
    .await?;
    Ok(())
}
