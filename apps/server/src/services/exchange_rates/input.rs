use minicajero_domain::validation::{DecimalOptions, Validator};
use minicajero_domain::{Decimal, Rate};
use serde_json::Value;

use crate::errors::ApiError;
use crate::models::RateMode;
use crate::services::inputs::as_object;

const MANUAL_RATE_MAX: i64 = 1_000_000_000;
const RATE_DECIMALS: u32 = 4;

/// Lee `{ rate }` de `PUT /exchange-rate/manual`: entre 0,0001 y 1e9, hasta 4 decimales. Devuelve la tasa × 10⁴.
pub fn parse_manual_rate(body: &Value) -> Result<i64, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let options = DecimalOptions {
        min: Some(Decimal::from_scaled(1, RATE_DECIMALS)),
        max: Some(Decimal::from_integer(MANUAL_RATE_MAX)),
        max_decimals: Some(RATE_DECIMALS),
    };
    let rate = validator.non_negative_number("rate", &options);
    validator.finish_with("Revisa la tasa de cambio")?;
    Rate::from_decimal(&rate)
        .map(Rate::scaled)
        .map_err(|_| ApiError::BadRequest {
            message: "Revisa la tasa de cambio".into(),
            details: None,
        })
}

/// Lee `{ mode }` de `PUT /exchange-rate/mode`.
pub fn parse_mode(body: &Value) -> Result<RateMode, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let mode = validator.one_of("mode", RateMode::ALL);
    validator.finish_with("Modo de tasa inválido")?;
    Ok(RateMode::parse(mode).unwrap_or(RateMode::Auto))
}
