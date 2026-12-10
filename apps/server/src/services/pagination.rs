//! Paginación de listados (`?limit&offset`), con los mismos límites y mensajes que 1.x.

use minicajero_domain::text::js_length;
use minicajero_domain::validation::{FORBIDDEN_CHARACTER_MESSAGE, has_forbidden_character};

use crate::errors::{ApiError, ErrorDetails};

/// 400 con `details.q` si el texto de búsqueda lleva un carácter no permitido o supera `max` caracteres.
pub fn check_search_text(q: &str, max: usize) -> Result<(), ApiError> {
    let message = if has_forbidden_character(q) {
        FORBIDDEN_CHARACTER_MESSAGE.to_owned()
    } else if js_length(q) > max {
        format!("Debe tener como máximo {max} caracteres")
    } else {
        return Ok(());
    };
    Err(ApiError::BadRequest {
        message: "Parámetros de búsqueda inválidos".into(),
        details: Some(ErrorDetails::from([("q".to_owned(), message)])),
    })
}

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;
const MAX_DIGITS: usize = 9;

/// Página pedida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagination {
    pub limit: i64,
    pub offset: i64,
}

fn read_integer(raw: Option<&str>, fallback: i64) -> Option<i64> {
    let raw = raw.map(str::trim).unwrap_or_default();
    if raw.is_empty() {
        return Some(fallback);
    }
    let digits = raw.len() <= MAX_DIGITS && raw.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| raw.parse().ok()).flatten()
}

/// Lee `limit` (1 a 200, 50 por defecto) y `offset` (≥ 0). 400 con detalle por campo.
pub fn parse_pagination(limit: Option<&str>, offset: Option<&str>) -> Result<Pagination, ApiError> {
    let mut details = ErrorDetails::new();
    let limit = read_integer(limit, DEFAULT_LIMIT).filter(|limit| (1..=MAX_LIMIT).contains(limit));
    let offset = read_integer(offset, 0);
    if limit.is_none() {
        details.insert("limit".into(), format!("Debe ser un entero entre 1 y {MAX_LIMIT}"));
    }
    if offset.is_none() {
        details.insert("offset".into(), "Debe ser un entero mayor o igual que 0".into());
    }
    match (limit, offset) {
        (Some(limit), Some(offset)) => Ok(Pagination { limit, offset }),
        _ => Err(ApiError::BadRequest {
            message: "Parámetros de paginación inválidos".into(),
            details: Some(details),
        }),
    }
}

/// Lee un indicador booleano de la query string (`1`/`true` o `0`/`false`). `None` si falta o está vacío.
pub fn parse_flag(raw: Option<&str>, field: &str) -> Result<Option<bool>, ApiError> {
    match raw.map(|flag| flag.trim().to_lowercase()).as_deref() {
        None | Some("") => Ok(None),
        Some("1" | "true") => Ok(Some(true)),
        Some("0" | "false") => Ok(Some(false)),
        Some(_) => Err(ApiError::BadRequest {
            message: "Parámetros de búsqueda inválidos".into(),
            details: Some(ErrorDetails::from([(field.to_owned(), "Debe ser 1 o 0".to_owned())])),
        }),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn lee_limites_por_defecto_y_rechaza_valores_invalidos() {
        assert_eq!(
            parse_pagination(None, None).unwrap(),
            Pagination { limit: 50, offset: 0 }
        );
        assert_eq!(
            parse_pagination(Some("2"), Some(" 4 ")).unwrap(),
            Pagination { limit: 2, offset: 4 }
        );
        for (limit, offset) in [
            (Some("0"), None),
            (Some("201"), None),
            (None, Some("-1")),
            (Some("x"), None),
        ] {
            assert!(parse_pagination(limit, offset).is_err());
        }
    }

    #[test]
    fn lee_indicadores_uno_o_cero() {
        assert_eq!(parse_flag(Some("TRUE"), "x").unwrap(), Some(true));
        assert_eq!(parse_flag(Some("0"), "x").unwrap(), Some(false));
        assert_eq!(parse_flag(None, "x").unwrap(), None);
        assert!(parse_flag(Some("si"), "x").is_err());
    }
}
