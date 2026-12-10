use std::str::FromStr;

use serde_json::Value;

use super::options::StringOptions;
use crate::decimal::Decimal;
use crate::text::{js_length, js_trim};

const SIGNIFICANT_DIGITS: usize = 15;

/// Mensaje de un texto con un carácter que la base de datos no admite.
pub const FORBIDDEN_CHARACTER_MESSAGE: &str = "Contiene caracteres no permitidos";

/// ¿El texto lleva el carácter nulo? PostgreSQL lo rechaza en cualquier texto.
pub fn has_forbidden_character(text: &str) -> bool {
    text.contains('\0')
}

/// ¿El campo falta? `null`, ausente y `""` cuentan como ausente.
pub fn is_missing(value: Option<&Value>) -> bool {
    matches!(value, None | Some(Value::Null)) || matches!(value, Some(Value::String(text)) if text.is_empty())
}

/// Ausente o texto en blanco.
pub fn is_blank(value: Option<&Value>) -> bool {
    is_missing(value) || matches!(value, Some(Value::String(text)) if js_trim(text).is_empty())
}

/// Número JSON como decimal exacto, leído desde su forma de texto.
pub fn json_decimal(value: &Value) -> Option<Decimal> {
    match value {
        Value::Number(number) => Decimal::from_str(&number.to_string()).ok(),
        _ => None,
    }
}

/// Decimales significativos, ignorando el ruido binario como `toPrecision(15)`: 0.1 + 0.2 tiene 1.
pub fn count_decimals(value: &Decimal) -> u32 {
    value.round_significant(SIGNIFICANT_DIGITS).decimals()
}

/// Valida un texto recortado con sus límites; devuelve el texto o el mensaje de error.
pub fn check_string(value: &Value, options: &StringOptions) -> Result<String, String> {
    let Value::String(text) = value else {
        return Err("Debe ser un texto".to_owned());
    };
    let trimmed = js_trim(text);
    if has_forbidden_character(trimmed) {
        return Err(FORBIDDEN_CHARACTER_MESSAGE.to_owned());
    }
    let length = js_length(trimmed);
    if let Some(min) = options.min.filter(|min| length < *min) {
        return Err(format!("Debe tener al menos {min} caracteres"));
    }
    if let Some(max) = options.max.filter(|max| length > *max) {
        return Err(format!("Debe tener como máximo {max} caracteres"));
    }
    if options.pattern.is_some_and(|pattern| !pattern(trimmed)) {
        return Err(options.pattern_message.unwrap_or("Formato inválido").to_owned());
    }
    Ok(trimmed.to_owned())
}

/// Mensaje si el número queda fuera de `[min, max]`.
pub fn range_error(value: &Decimal, min: Option<&Decimal>, max: Option<&Decimal>) -> Option<String> {
    if let Some(min) = min.filter(|min| value < *min) {
        return Some(format!("Debe ser mayor o igual que {}", min.to_es_ve()));
    }
    max.filter(|max| value > *max)
        .map(|max| format!("Debe ser menor o igual que {}", max.to_es_ve()))
}
