use minicajero_domain::validation::{StringOptions, Validator};
use rocket::serde::json::Value;

use crate::errors::ApiError;
use crate::models::Platform;
use crate::services::inputs::{as_object, read_device, read_email, read_new_password};

const KEY_MAX_LENGTH: usize = 40;
const BUSINESS_NAME_MAX_LENGTH: usize = 120;

/// Datos validados de `POST /auth/activate`.
pub struct ActivateInput {
    pub key: String,
    pub email: String,
    pub password: String,
    pub business_name: String,
    pub device_name: String,
    pub platform: Platform,
}

/// Valida el cuerpo y acumula un error por campo.
pub fn parse_activate(body: &Value) -> Result<ActivateInput, ApiError> {
    let data = as_object(body)?;
    let mut validator = Validator::new(data);
    let key = validator.required_string("key", &StringOptions::max(KEY_MAX_LENGTH));
    let email = read_email(&mut validator, "email");
    let password = read_new_password(&mut validator, "password");
    let business_name = validator.required_string("business_name", &StringOptions::max(BUSINESS_NAME_MAX_LENGTH));
    let (device_name, platform) = read_device(&mut validator);
    validator.finish()?;
    Ok(ActivateInput {
        key,
        email,
        password,
        business_name,
        device_name,
        platform,
    })
}
