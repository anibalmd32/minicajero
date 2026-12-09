use serde_json::Value;

use super::checks::{check_string, is_blank, is_missing};
use super::{REQUIRED_MESSAGE, StringOptions, Validator};

impl Validator<'_> {
    /// Texto obligatorio, recortado.
    pub fn required_string(&mut self, field: &str, options: &StringOptions) -> String {
        if is_blank(self.raw(field)) {
            self.add_error(field, REQUIRED_MESSAGE);
            return String::new();
        }
        let options = StringOptions {
            min: Some(options.min.unwrap_or(1)),
            ..*options
        };
        self.string_or_none(field, &options).unwrap_or_default()
    }

    /// Texto opcional: vacío o ausente devuelve `None`.
    pub fn optional_string(&mut self, field: &str, options: &StringOptions) -> Option<String> {
        if is_blank(self.raw(field)) {
            return None;
        }
        self.string_or_none(field, options)
    }

    /// Una de las opciones permitidas.
    pub fn one_of<'o>(&mut self, field: &str, allowed: &[&'o str]) -> &'o str {
        self.choice(field, allowed, false).unwrap_or_default()
    }

    /// Una de las opciones permitidas, o `None` si falta.
    pub fn optional_one_of<'o>(&mut self, field: &str, allowed: &[&'o str]) -> Option<&'o str> {
        self.choice(field, allowed, true)
    }

    /// Verdadero o falso.
    pub fn boolean(&mut self, field: &str) -> bool {
        self.flag(field, false).unwrap_or_default()
    }

    /// Verdadero o falso, o `None` si falta.
    pub fn optional_boolean(&mut self, field: &str) -> Option<bool> {
        self.flag(field, true)
    }

    fn string_or_none(&mut self, field: &str, options: &StringOptions) -> Option<String> {
        let value = self.raw(field)?;
        check_string(value, options)
            .map_err(|message| self.add_error(field, message))
            .ok()
    }

    fn choice<'o>(&mut self, field: &str, allowed: &[&'o str], optional: bool) -> Option<&'o str> {
        let fallback = allowed.first().copied().unwrap_or_default();
        let value = self.raw(field);
        if is_missing(value) {
            return self.missing(field, optional, fallback);
        }
        let found = value
            .and_then(Value::as_str)
            .and_then(|text| allowed.iter().find(|option| **option == text).copied());
        Some(found.unwrap_or_else(|| {
            let message = format!("Valor no permitido. Opciones: {}", allowed.join(", "));
            self.invalid(field, message, fallback)
        }))
    }

    fn flag(&mut self, field: &str, optional: bool) -> Option<bool> {
        match self.raw(field) {
            value if is_missing(value) => self.missing(field, optional, false),
            Some(Value::Bool(flag)) => Some(*flag),
            _ => Some(self.invalid(field, "Debe ser verdadero o falso", false)),
        }
    }
}
