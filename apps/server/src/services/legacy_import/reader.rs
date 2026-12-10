//! Lectura del respaldo de 1.x con `rusqlite` en solo lectura: cabecera, integridad, versión 7 y todas las filas.
//! Se ejecuta en un hilo bloqueante, antes de abrir la transacción de PostgreSQL.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};

use super::model::LegacyData;
use super::reader_rows::{customers, products, settings};
use super::reader_sales::{invoices, items, movements, payments};
use super::validate::validate;
use super::values::{invalid_file, unreadable};
use crate::errors::ApiError;

const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";
const LEGACY_VERSION: i64 = 7;
const FIRST_MIGRATION: &str = "esquema_inicial";

fn hash_and_check_header(path: &Path) -> Result<String, ApiError> {
    let mut file = File::open(path).map_err(|_| invalid_file("no se pudo leer"))?;
    let (mut hasher, mut buffer, mut first) = (Sha256::new(), vec![0_u8; 64 * 1024], true);
    loop {
        let read = file.read(&mut buffer).map_err(|_| invalid_file("no se pudo leer"))?;
        if first && (read < SQLITE_HEADER.len() || &buffer[..SQLITE_HEADER.len()] != SQLITE_HEADER) {
            return Err(invalid_file("no se pudo abrir como base de datos SQLite"));
        }
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        first = false;
    }
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

fn check_integrity(conn: &Connection) -> Result<(), ApiError> {
    let result: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(unreadable)?;
    match result.as_str() {
        "ok" => Ok(()),
        _ => Err(invalid_file("la base de datos está dañada")),
    }
}

fn check_version(conn: &Connection) -> Result<(), ApiError> {
    let first: Option<String> = conn
        .query_row("SELECT name FROM schema_migrations WHERE version = 1", [], |row| {
            row.get(0)
        })
        .map_err(|_| invalid_file("no tiene el registro de versiones de la aplicación"))?;
    if first.as_deref() != Some(FIRST_MIGRATION) {
        return Err(invalid_file("no fue creado por MiniCajero 1.x"));
    }
    let version: i64 = conn
        .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| row.get(0))
        .map_err(unreadable)?;
    if version != LEGACY_VERSION {
        let message = "El respaldo es de otra versión de MiniCajero 1.x. Actualiza la app 1.x a la última versión y crea un respaldo nuevo.";
        return Err(ApiError::BadRequest {
            message: message.into(),
            details: None,
        });
    }
    Ok(())
}

/// Lee y valida el respaldo completo. 400 si no es SQLite, está dañado o es de otra versión.
pub fn read_legacy(path: &Path) -> Result<LegacyData, ApiError> {
    let sha256 = hash_and_check_header(path)?;
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)
        .map_err(|_| invalid_file("no se pudo abrir como base de datos SQLite"))?;
    check_integrity(&conn)?;
    check_version(&conn)?;
    let data = LegacyData {
        sha256,
        settings: settings(&conn)?,
        customers: customers(&conn)?,
        products: products(&conn)?,
        invoices: invoices(&conn)?,
        items: items(&conn)?,
        payments: payments(&conn)?,
        movements: movements(&conn)?,
    };
    validate(&data)?;
    Ok(data)
}
