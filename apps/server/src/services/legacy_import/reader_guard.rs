//! Apertura del respaldo de 1.x como archivo **no confiable**: lo sube un cliente y puede estar hecho a mano.
//! Solo lectura, sin vistas, disparadores ni tablas virtuales, con tamaño máximo por valor, tope de filas y
//! plazo de lectura. Un archivo que no tenga exactamente las tablas de 1.x se rechaza antes de leer una fila.

use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::config::DbConfig;
use rusqlite::limits::Limit;
use rusqlite::{Connection, OpenFlags};

use super::values::{invalid_file, unreadable};
use crate::errors::ApiError;

/// Plazo para leer el respaldo entero. Al vencer, SQLite corta la consulta en curso.
pub const READ_DEADLINE: Duration = Duration::from_secs(120);
/// Tamaño máximo de un texto del respaldo. Los campos de 1.x no pasan de 500 caracteres.
pub const MAX_VALUE_BYTES: i32 = 16 * 1024;
const PROGRESS_STEP: i32 = 10_000;

/// Tablas que debe tener el respaldo y sus filas máximas.
pub const TABLES: [(&str, i64); 8] = [
    ("schema_migrations", 1_000),
    ("settings", 1_000),
    ("customers", 50_000),
    ("products", 50_000),
    ("invoices", 200_000),
    ("invoice_items", 600_000),
    ("payments", 300_000),
    ("stock_movements", 600_000),
];

fn harden(conn: &Connection) -> Result<(), ApiError> {
    let settings = [
        (DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true),
        (DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false),
        (DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false),
        (DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false),
    ];
    for (setting, value) in settings {
        conn.set_db_config(setting, value).map_err(unreadable)?;
    }
    conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_VALUE_BYTES)
        .map_err(unreadable)?;
    Ok(())
}

fn schema_objects(conn: &Connection) -> Result<Vec<(String, String, String)>, ApiError> {
    let mut statement = conn
        .prepare("SELECT type, name, coalesce(sql, '') FROM sqlite_schema")
        .map_err(unreadable)?;
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(unreadable)?;
    rows.map(|row| row.map_err(unreadable)).collect()
}

fn has_generated_columns(conn: &Connection, table: &str) -> Result<bool, ApiError> {
    let hidden: i64 = conn
        .query_row(
            "SELECT count(*) FROM pragma_table_xinfo(?1) WHERE hidden <> 0",
            [table],
            |row| row.get(0),
        )
        .map_err(unreadable)?;
    Ok(hidden > 0)
}

fn check_schema(conn: &Connection) -> Result<(), ApiError> {
    let objects = schema_objects(conn)?;
    let foreign = objects.iter().any(|(kind, _, sql)| {
        kind == "view" || kind == "trigger" || sql.trim_start().to_ascii_uppercase().starts_with("CREATE VIRTUAL")
    });
    if foreign {
        return Err(invalid_file(
            "tiene vistas, disparadores o tablas que MiniCajero 1.x no crea",
        ));
    }
    for (table, _) in TABLES {
        let is_table = objects.iter().any(|(kind, name, _)| kind == "table" && name == table);
        if !is_table || has_generated_columns(conn, table)? {
            return Err(invalid_file("no tiene las tablas de MiniCajero 1.x"));
        }
    }
    Ok(())
}

fn check_sizes(conn: &Connection) -> Result<(), ApiError> {
    for (table, max_rows) in TABLES {
        let rows: i64 = conn
            .query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |row| row.get(0))
            .map_err(unreadable)?;
        if rows > max_rows {
            return Err(invalid_file(&format!(
                "la tabla {table} tiene {rows} filas y el máximo que se puede importar es {max_rows}"
            )));
        }
    }
    Ok(())
}

/// Abre el archivo con todas las defensas puestas y comprueba su esquema y su tamaño. 400 si no es un respaldo
/// de 1.x tal como la app lo crea.
pub fn open_guarded(path: &Path) -> Result<Connection, ApiError> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut conn = Connection::open_with_flags(path, flags)
        .map_err(|_| invalid_file("no se pudo abrir como base de datos SQLite"))?;
    harden(&conn)?;
    let deadline = Instant::now() + READ_DEADLINE;
    conn.progress_handler(PROGRESS_STEP, Some(move || Instant::now() > deadline))
        .map_err(unreadable)?;
    check_schema(&conn)?;
    check_sizes(&conn)?;
    Ok(conn)
}
