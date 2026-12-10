//! Validación parcial de `PUT /settings`: solo se validan y aplican los campos presentes en el cuerpo.

use minicajero_domain::Decimal;
use minicajero_domain::documents::{is_business_phone, is_business_rif, normalize_business_rif};
use minicajero_domain::validation::{DecimalOptions, IntegerOptions, StringOptions, Validator};
use serde_json::{Map, Value};

use crate::errors::ApiError;
use crate::models::DisplayCurrency;
use crate::repositories::settings::SettingsRow;

const NAME_MAX_LENGTH: usize = 120;
const RIF_MAX_LENGTH: usize = 20;
const ADDRESS_MAX_LENGTH: usize = 250;
const PHONE_MAX_LENGTH: usize = 20;
const LOW_STOCK_THRESHOLD_MAX: i64 = 1_000_000;
const PERCENT_MAX: i64 = 100;
const PERCENT_DECIMALS: u32 = 2;

/// Campos de la configuración en el orden de la API.
pub const FIELDS: [&str; 7] = [
    "business_name",
    "business_rif",
    "business_address",
    "business_phone",
    "iva_percent",
    "display_currency",
    "low_stock_threshold",
];

fn optional_text(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.is_empty())
}

fn read_rif(validator: &mut Validator<'_>) -> Option<String> {
    let options = StringOptions {
        max: Some(RIF_MAX_LENGTH),
        pattern: Some(is_business_rif),
        pattern_message: Some("RIF inválido. Ejemplo: J-12345678-9"),
        ..StringOptions::default()
    };
    validator
        .optional_string("business_rif", &options)
        .and_then(|rif| normalize_business_rif(&rif))
}

fn read_phone(validator: &mut Validator<'_>) -> Option<String> {
    let options = StringOptions {
        max: Some(PHONE_MAX_LENGTH),
        pattern: Some(is_business_phone),
        pattern_message: Some("Teléfono inválido (mínimo 7 dígitos). Ejemplo: 0412-1234567"),
        ..StringOptions::default()
    };
    optional_text(validator.optional_string("business_phone", &options))
}

fn read_percent(validator: &mut Validator<'_>) -> i64 {
    let options = DecimalOptions {
        max: Some(Decimal::from_integer(PERCENT_MAX)),
        max_decimals: Some(PERCENT_DECIMALS),
        ..DecimalOptions::default()
    };
    let percent = validator.non_negative_number("iva_percent", &options);
    percent
        .to_scaled(PERCENT_DECIMALS)
        .and_then(|scaled| i64::try_from(scaled).ok())
        .unwrap_or_default()
}

fn read_threshold(validator: &mut Validator<'_>) -> i32 {
    let options = IntegerOptions {
        min: Some(0),
        max: Some(LOW_STOCK_THRESHOLD_MAX),
    };
    i32::try_from(validator.integer("low_stock_threshold", options)).unwrap_or_default()
}

fn apply_field(validator: &mut Validator<'_>, field: &str, row: &mut SettingsRow) {
    match field {
        "business_name" => row.name = validator.required_string(field, &StringOptions::max(NAME_MAX_LENGTH)),
        "business_rif" => row.rif = read_rif(validator),
        "business_address" => {
            let address = validator.optional_string(field, &StringOptions::max(ADDRESS_MAX_LENGTH));
            row.address = optional_text(address);
        }
        "business_phone" => row.phone = read_phone(validator),
        "iva_percent" => row.tax_percent_scaled = read_percent(validator),
        "display_currency" => row.display_currency = validator.one_of(field, DisplayCurrency::ALL).to_owned(),
        "low_stock_threshold" => row.low_stock_threshold = read_threshold(validator),
        _ => {}
    }
}

/// Aplica los cambios presentes en `body` sobre la configuración actual. 400 con detalle por campo.
pub fn apply_changes(body: &Map<String, Value>, current: &SettingsRow) -> Result<SettingsRow, ApiError> {
    let mut validator = Validator::new(body);
    let mut next = current.clone();
    for field in FIELDS.iter().filter(|field| body.contains_key(**field)) {
        apply_field(&mut validator, field, &mut next);
    }
    validator.finish_with("Revisa los datos de la configuración")?;
    Ok(next)
}

/// Campos de la API que cambian entre dos configuraciones.
pub fn changed_fields(before: &SettingsRow, after: &SettingsRow) -> Vec<String> {
    let differences = [
        before.name != after.name,
        before.rif != after.rif,
        before.address != after.address,
        before.phone != after.phone,
        before.tax_percent_scaled != after.tax_percent_scaled,
        before.display_currency != after.display_currency,
        before.low_stock_threshold != after.low_stock_threshold,
    ];
    FIELDS
        .iter()
        .zip(differences)
        .filter(|(_, changed)| *changed)
        .map(|(field, _)| (*field).to_owned())
        .collect()
}
