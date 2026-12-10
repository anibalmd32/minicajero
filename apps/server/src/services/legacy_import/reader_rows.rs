//! Filas de configuración, clientes y productos de 1.x. Las claves de búsqueda de 1.x no se leen.

use rusqlite::{Connection, Row};

use super::model::{LegacyCustomer, LegacyProduct, LegacySettings};
use super::values::{non_empty, unreadable};
use crate::errors::ApiError;

/// Todas las filas de una consulta, ya convertidas.
pub fn read<R>(
    conn: &Connection,
    sql: &str,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<R>,
) -> Result<Vec<R>, ApiError> {
    let mut statement = conn.prepare(sql).map_err(unreadable)?;
    let rows = statement.query_map([], map).map_err(unreadable)?;
    rows.map(|row| row.map_err(unreadable)).collect()
}

fn setting(conn: &Connection, key: &str) -> Result<String, ApiError> {
    let found = conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
        row.get::<_, String>(0)
    });
    match found {
        Ok(value) => Ok(value.trim().to_owned()),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(String::new()),
        Err(error) => Err(unreadable(error)),
    }
}

pub fn settings(conn: &Connection) -> Result<LegacySettings, ApiError> {
    let tax = setting(conn, "tax_percent")?;
    Ok(LegacySettings {
        business_name: setting(conn, "business_name")?,
        rif: setting(conn, "business_rif")?,
        address: setting(conn, "business_address")?,
        phone: setting(conn, "business_phone")?,
        tax_percent: if tax.is_empty() { "0".to_owned() } else { tax },
        display_currency: setting(conn, "display_currency")?,
        low_stock_threshold: setting(conn, "low_stock_threshold")?.parse().unwrap_or(5),
    })
}

fn customer(row: &Row<'_>) -> rusqlite::Result<LegacyCustomer> {
    Ok(LegacyCustomer {
        id: row.get(0)?,
        first_name: row.get(1)?,
        last_name: row.get(2)?,
        doc_type: row.get(3)?,
        doc_number: row.get(4)?,
        phone: non_empty(row.get(5)?),
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

pub fn customers(conn: &Connection) -> Result<Vec<LegacyCustomer>, ApiError> {
    let sql = "SELECT id, first_name, last_name, doc_type, doc_number, phone, created_at, updated_at FROM customers ORDER BY id";
    read(conn, sql, customer)
}

fn product(row: &Row<'_>) -> rusqlite::Result<LegacyProduct> {
    Ok(LegacyProduct {
        id: row.get(0)?,
        code: non_empty(row.get(1)?),
        name: row.get(2)?,
        price_usd_cents: row.get(3)?,
        stock: row.get(4)?,
        active: row.get::<_, i64>(5)? == 1,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

pub fn products(conn: &Connection) -> Result<Vec<LegacyProduct>, ApiError> {
    let sql = "SELECT id, code, name, price_usd_cents, stock, active, created_at, updated_at FROM products ORDER BY id";
    read(conn, sql, product)
}
