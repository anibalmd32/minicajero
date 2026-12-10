use minicajero_domain::validation::{StringOptions, Validator};
use rocket::serde::json::Value;

use crate::errors::ApiError;
use crate::models::Platform;
use crate::services::inputs::{as_object, read_device};

const CODE_MAX_LENGTH: usize = 20;

/// Datos validados de `POST /auth/link`.
pub struct LinkInput {
    pub code: String,
    pub device_name: String,
    pub platform: Platform,
}

pub fn parse_link(body: &Value) -> Result<LinkInput, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let code = validator.required_string("code", &StringOptions::max(CODE_MAX_LENGTH));
    let (device_name, platform) = read_device(&mut validator);
    validator.finish()?;
    Ok(LinkInput {
        code,
        device_name,
        platform,
    })
}
