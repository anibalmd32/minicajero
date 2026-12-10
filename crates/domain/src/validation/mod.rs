//! Validación de cuerpos JSON que acumula un error por campo y produce el `details` de la API.

mod checks;
mod fields;
mod numbers;
mod options;

use std::collections::BTreeMap;

use serde_json::{Map, Value};

pub use checks::{
    FORBIDDEN_CHARACTER_MESSAGE, count_decimals, has_forbidden_character, is_blank, is_missing, json_decimal,
};
pub use options::{DecimalOptions, IntegerOptions, Pattern, StringOptions};

/// Mensaje de un campo obligatorio ausente.
pub const REQUIRED_MESSAGE: &str = "Este campo es obligatorio";

/// Mensaje general de un formulario con errores.
pub const INVALID_FORM_MESSAGE: &str = "Hay datos inválidos en el formulario";

/// Errores de validación: mensaje general y un mensaje por campo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct ValidationErrors {
    pub message: String,
    pub details: BTreeMap<String, String>,
}

/// Valida los campos de un objeto JSON acumulando el primer error de cada campo.
/// Si un campo es inválido el método devuelve un valor de relleno: no lo uses antes de [`Validator::finish`].
pub struct Validator<'a> {
    data: &'a Map<String, Value>,
    errors: BTreeMap<String, String>,
}

impl<'a> Validator<'a> {
    pub fn new(data: &'a Map<String, Value>) -> Self {
        Self {
            data,
            errors: BTreeMap::new(),
        }
    }

    /// Valor crudo de un campo.
    pub fn raw(&self, field: &str) -> Option<&'a Value> {
        self.data.get(field)
    }

    /// Registra un error (solo el primero por campo).
    pub fn add_error(&mut self, field: &str, message: impl Into<String>) {
        self.errors.entry(field.to_owned()).or_insert_with(|| message.into());
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// ¿El campo viene informado?
    pub fn has(&self, field: &str) -> bool {
        !is_missing(self.raw(field))
    }

    /// Termina con el mensaje general por defecto.
    pub fn finish(self) -> Result<(), ValidationErrors> {
        self.finish_with(INVALID_FORM_MESSAGE)
    }

    /// Termina con un mensaje general propio si hubo errores.
    pub fn finish_with(self, message: &str) -> Result<(), ValidationErrors> {
        if self.errors.is_empty() {
            return Ok(());
        }
        Err(ValidationErrors {
            message: message.to_owned(),
            details: self.errors,
        })
    }

    fn missing<T>(&mut self, field: &str, optional: bool, fallback: T) -> Option<T> {
        if optional {
            return None;
        }
        self.add_error(field, REQUIRED_MESSAGE);
        Some(fallback)
    }

    fn invalid<T>(&mut self, field: &str, message: impl Into<String>, fallback: T) -> T {
        self.add_error(field, message);
        fallback
    }
}
