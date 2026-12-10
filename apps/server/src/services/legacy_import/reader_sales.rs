//! Filas de facturas, líneas, abonos y movimientos de 1.x. Las columnas `REAL` (tasas e IVA) se leen como texto,
//! nunca como coma flotante.

use rusqlite::{Connection, Row};

use super::model::{LegacyInvoice, LegacyItem, LegacyMovement, LegacyPayment};
use super::reader_rows::read;
use super::values::non_empty;
use crate::errors::ApiError;

fn invoice(row: &Row<'_>) -> rusqlite::Result<LegacyInvoice> {
    Ok(LegacyInvoice {
        id: row.get(0)?,
        number: row.get(1)?,
        customer_id: row.get(2)?,
        status: row.get(3)?,
        payment_type: row.get(4)?,
        rate: row.get(5)?,
        tax_percent: row.get(6)?,
        amounts: [
            row.get(7)?,
            row.get(8)?,
            row.get(9)?,
            row.get(10)?,
            row.get(11)?,
            row.get(12)?,
        ],
        notes: non_empty(row.get(13)?),
        created_at: row.get(14)?,
        voided_at: row.get(15)?,
        void_reason: non_empty(row.get(16)?),
    })
}

pub fn invoices(conn: &Connection) -> Result<Vec<LegacyInvoice>, ApiError> {
    let sql = "SELECT id, number, customer_id, status, payment_type, CAST(rate AS TEXT), CAST(tax_percent AS TEXT),
                      subtotal_usd_cents, tax_usd_cents, total_usd_cents, subtotal_bs_cents, tax_bs_cents, total_bs_cents,
                      notes, created_at, voided_at, void_reason FROM invoices ORDER BY id";
    read(conn, sql, invoice)
}

pub fn items(conn: &Connection) -> Result<Vec<LegacyItem>, ApiError> {
    let sql = "SELECT invoice_id, product_id, product_name, quantity, unit_price_usd_cents, unit_price_bs_cents,
                      line_total_usd_cents, line_total_bs_cents FROM invoice_items ORDER BY invoice_id, id";
    read(conn, sql, |row| {
        let amounts = [row.get(4)?, row.get(5)?, row.get(6)?, row.get(7)?];
        Ok(LegacyItem {
            invoice_id: row.get(0)?,
            product_id: row.get(1)?,
            product_name: row.get(2)?,
            quantity: row.get(3)?,
            amounts,
        })
    })
}

fn payment(row: &Row<'_>) -> rusqlite::Result<LegacyPayment> {
    Ok(LegacyPayment {
        invoice_id: row.get(0)?,
        amount_usd_cents: row.get(1)?,
        amount_bs_cents: row.get(2)?,
        currency: row.get(3)?,
        rate: row.get(4)?,
        notes: non_empty(row.get(5)?),
        created_at: row.get(6)?,
    })
}

pub fn payments(conn: &Connection) -> Result<Vec<LegacyPayment>, ApiError> {
    let sql = "SELECT invoice_id, amount_usd_cents, amount_bs_cents, currency, CAST(rate AS TEXT), notes, created_at
               FROM payments ORDER BY id";
    read(conn, sql, payment)
}

pub fn movements(conn: &Connection) -> Result<Vec<LegacyMovement>, ApiError> {
    let sql = "SELECT product_id, delta, stock_after, reason, created_at FROM stock_movements ORDER BY id";
    read(conn, sql, |row| {
        let reason = non_empty(row.get(3)?);
        Ok(LegacyMovement {
            product_id: row.get(0)?,
            delta: row.get(1)?,
            stock_after: row.get(2)?,
            reason,
            created_at: row.get(4)?,
        })
    })
}
