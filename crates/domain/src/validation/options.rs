use crate::decimal::Decimal;

/// Comprobación de formato de un texto ya recortado.
pub type Pattern = fn(&str) -> bool;

/// Opciones de un campo de texto.
#[derive(Debug, Clone, Copy, Default)]
pub struct StringOptions {
    /// Longitud mínima tras recortar espacios (1 en los obligatorios).
    pub min: Option<usize>,
    /// Longitud máxima tras recortar espacios.
    pub max: Option<usize>,
    /// Formato que debe cumplir el valor recortado.
    pub pattern: Option<Pattern>,
    /// Mensaje si no cumple `pattern`.
    pub pattern_message: Option<&'static str>,
}

impl StringOptions {
    /// Solo longitud máxima.
    pub fn max(max: usize) -> Self {
        Self {
            max: Some(max),
            ..Self::default()
        }
    }
}

/// Límites de un número entero.
#[derive(Debug, Clone, Copy, Default)]
pub struct IntegerOptions {
    pub min: Option<i64>,
    pub max: Option<i64>,
}

/// Límites de un número decimal.
#[derive(Debug, Clone, Default)]
pub struct DecimalOptions {
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
    /// Máximo de decimales (2 para montos, 4 para tasas).
    pub max_decimals: Option<u32>,
}
