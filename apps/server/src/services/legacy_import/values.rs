//! Errores de lectura del respaldo de 1.x y textos vacíos.

use crate::errors::ApiError;

/// 400: el archivo no es un respaldo válido.
pub fn invalid_file(reason: &str) -> ApiError {
    ApiError::BadRequest {
        message: format!("El archivo no es un respaldo válido de MiniCajero: {reason}"),
        details: None,
    }
}

/// Error de SQLite al leer filas: el archivo no se pudo leer.
pub fn unreadable(error: rusqlite::Error) -> ApiError {
    tracing::warn!(cause = %error, "no se pudo leer el respaldo de 1.x");
    invalid_file("no es una base de datos SQLite legible")
}

/// Texto vacío o en blanco como `None`.
pub fn non_empty(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}
