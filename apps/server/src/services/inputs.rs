//! Lectura y validación de los campos comunes a las altas de sesión.

use minicajero_domain::text::js_length;
use minicajero_domain::validation::{REQUIRED_MESSAGE, StringOptions, ValidationErrors, Validator};
use rocket::serde::json::Value;
use serde_json::Map;

use crate::errors::ApiError;
use crate::models::Platform;
use crate::security::password::{PASSWORD_MAX_LENGTH, PASSWORD_MIN_LENGTH};

const EMAIL_MAX_LENGTH: usize = 254;
const DEVICE_NAME_MAX_LENGTH: usize = 60;

/// El cuerpo debe ser un objeto JSON.
pub fn as_object(body: &Value) -> Result<&Map<String, Value>, ApiError> {
    body.as_object().ok_or_else(|| ApiError::BadRequest {
        message: "El cuerpo debe ser un objeto JSON".into(),
        details: None,
    })
}

fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !text.chars().any(char::is_whitespace)
}

/// Correo obligatorio, recortado y en minúsculas.
pub fn read_email(validator: &mut Validator<'_>, field: &str) -> String {
    let options = StringOptions {
        max: Some(EMAIL_MAX_LENGTH),
        pattern: Some(is_email),
        pattern_message: Some("Escribe un correo válido. Ejemplo: nombre@correo.com"),
        ..StringOptions::default()
    };
    validator.required_string(field, &options).to_lowercase()
}

/// Contraseña nueva: sin recortar, entre 8 y 128 caracteres.
pub fn read_new_password(validator: &mut Validator<'_>, field: &str) -> String {
    let Some(Value::String(password)) = validator.raw(field) else {
        let message = if validator.has(field) {
            "Debe ser un texto"
        } else {
            REQUIRED_MESSAGE
        };
        validator.add_error(field, message);
        return String::new();
    };
    let length = js_length(password);
    if length < PASSWORD_MIN_LENGTH {
        validator.add_error(field, format!("Debe tener al menos {PASSWORD_MIN_LENGTH} caracteres"));
    } else if length > PASSWORD_MAX_LENGTH {
        validator.add_error(
            field,
            format!("Debe tener como máximo {PASSWORD_MAX_LENGTH} caracteres"),
        );
    }
    password.clone()
}

/// Contraseña escrita para entrar: solo se exige que sea texto no vacío y no exagerado.
pub fn read_password(validator: &mut Validator<'_>, field: &str) -> String {
    match validator.raw(field) {
        Some(Value::String(password)) if !password.is_empty() && js_length(password) <= PASSWORD_MAX_LENGTH => {
            password.clone()
        }
        _ => {
            validator.add_error(field, "Escribe la contraseña");
            String::new()
        }
    }
}

/// Nombre y plataforma del dispositivo.
pub fn read_device(validator: &mut Validator<'_>) -> (String, Platform) {
    let name = validator.required_string("device_name", &StringOptions::max(DEVICE_NAME_MAX_LENGTH));
    let platform = validator.one_of("platform", Platform::ALL);
    (name, Platform::parse(platform).unwrap_or(Platform::Web))
}

impl From<ValidationErrors> for ApiError {
    fn from(errors: ValidationErrors) -> Self {
        Self::BadRequest {
            message: errors.message,
            details: Some(errors.details),
        }
    }
}

/// Cuerpo JSON opcional de una petición: vacío vale `{}`. Un texto que no es JSON es un 400, no una petición
/// sin datos: una anulación con el cuerpo cortado no debe ejecutarse sin su motivo.
pub fn optional_json(body: &str) -> Result<Value, ApiError> {
    if body.trim().is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    serde_json::from_str(body).map_err(|_| ApiError::BadRequest {
        message: "El cuerpo no es JSON válido".into(),
        details: None,
    })
}
