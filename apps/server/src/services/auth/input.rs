use minicajero_domain::validation::Validator;
use rocket::serde::json::Value;

use crate::errors::ApiError;
use crate::models::Platform;
use crate::services::inputs::{as_object, read_device, read_email, read_new_password, read_password};

/// Datos validados de `POST /auth/login`.
pub struct LoginInput {
    pub email: String,
    pub password: String,
    pub device_name: String,
    pub platform: Platform,
}

/// Datos validados de `POST /auth/password`.
pub struct PasswordChangeInput {
    pub current: String,
    pub new: String,
}

pub fn parse_login(body: &Value) -> Result<LoginInput, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let email = read_email(&mut validator, "email");
    let password = read_password(&mut validator, "password");
    let (device_name, platform) = read_device(&mut validator);
    validator.finish()?;
    Ok(LoginInput {
        email,
        password,
        device_name,
        platform,
    })
}

pub fn parse_password_change(body: &Value) -> Result<PasswordChangeInput, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let current = read_password(&mut validator, "current");
    let new = read_new_password(&mut validator, "new");
    validator.finish()?;
    Ok(PasswordChangeInput { current, new })
}
