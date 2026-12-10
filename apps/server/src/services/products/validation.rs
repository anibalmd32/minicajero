//! Validación de productos, igual a `product-validation.ts` de 1.x.

use minicajero_domain::Decimal;
use minicajero_domain::money::{AMOUNT_DECIMALS, PRODUCT_PRICE_MAX_USD};
use minicajero_domain::product_code::{PRODUCT_CODE_MAX_LENGTH, normalize_product_code};
use minicajero_domain::text::{collapse_spaces, search_key, search_text};
use minicajero_domain::validation::{DecimalOptions, IntegerOptions, StringOptions, Validator, json_decimal};
use serde_json::{Map, Value};

use crate::errors::ApiError;
use crate::repositories::products::{ProductRecord, ProductRow};

const NAME_MAX_LENGTH: usize = 120;
/// Stock máximo de un producto.
pub const STOCK_MAX: i64 = 1_000_000_000;
const INVALID_PRODUCT: &str = "Revisa los datos del producto";

/// Datos editables de un producto ya validados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductData {
    pub code: Option<String>,
    pub name: String,
    pub price_usd_cents: i64,
    pub active: bool,
}

fn is_code(text: &str) -> bool {
    normalize_product_code(text).is_some()
}

fn read_code(validator: &mut Validator<'_>) -> Option<String> {
    let options = StringOptions {
        max: Some(PRODUCT_CODE_MAX_LENGTH),
        pattern: Some(is_code),
        pattern_message: Some("Solo letras sin tildes, números y símbolos. Ejemplo: ABC-001"),
        ..StringOptions::default()
    };
    validator
        .optional_string("code", &options)
        .map(|code| code.to_uppercase())
}

fn has_letter_or_digit(text: &str) -> bool {
    text.chars()
        .any(|letter| letter.is_alphabetic() || letter.is_ascii_digit())
}

fn read_name(validator: &mut Validator<'_>) -> String {
    let options = StringOptions {
        max: Some(NAME_MAX_LENGTH),
        pattern: Some(has_letter_or_digit),
        pattern_message: Some("Debe contener letras o números"),
        ..StringOptions::default()
    };
    collapse_spaces(&validator.required_string("name", &options))
}

fn read_price_cents(validator: &mut Validator<'_>) -> i64 {
    let options = DecimalOptions {
        max: Some(Decimal::from_integer(PRODUCT_PRICE_MAX_USD)),
        max_decimals: Some(AMOUNT_DECIMALS),
        ..DecimalOptions::default()
    };
    let price = validator.non_negative_number("price_usd", &options);
    price
        .to_scaled(AMOUNT_DECIMALS)
        .and_then(|cents| i64::try_from(cents).ok())
        .unwrap_or_default()
}

/// Producto nuevo: `price_usd` en USD con hasta 2 decimales, código en mayúsculas, `stock` (0 por defecto) y
/// `active` (verdadero por defecto) opcionales.
pub fn validate_new_product(body: &Map<String, Value>) -> Result<(ProductData, i32), ApiError> {
    let mut validator = Validator::new(body);
    let code = read_code(&mut validator);
    let name = read_name(&mut validator);
    let price_usd_cents = read_price_cents(&mut validator);
    let stock_options = IntegerOptions {
        min: Some(0),
        max: Some(STOCK_MAX),
    };
    let stock = validator.optional_integer("stock", stock_options).unwrap_or(0);
    let active = validator.optional_boolean("active").unwrap_or(true);
    validator.finish_with(INVALID_PRODUCT)?;
    let data = ProductData {
        code,
        name,
        price_usd_cents,
        active,
    };
    Ok((data, i32::try_from(stock).unwrap_or_default()))
}

/// Edición: `code` y `active` omitidos se conservan (`code` nulo o vacío lo borra); el stock no se edita aquí
/// (si se envía debe coincidir con el actual).
pub fn validate_product_update(body: &Map<String, Value>, current: &ProductRow) -> Result<ProductData, ApiError> {
    let mut validator = Validator::new(body);
    let code = match body.contains_key("code") {
        true => read_code(&mut validator),
        false => current.code.clone(),
    };
    let name = read_name(&mut validator);
    let price_usd_cents = read_price_cents(&mut validator);
    let active = validator.optional_boolean("active").unwrap_or(current.active);
    let same_stock = body.get("stock").and_then(json_decimal) == Some(Decimal::from_integer(current.stock.into()));
    if validator.has("stock") && !same_stock {
        validator.add_error("stock", "El stock no se edita aquí: usa el ajuste de stock");
    }
    validator.finish_with(INVALID_PRODUCT)?;
    Ok(ProductData {
        code,
        name,
        price_usd_cents,
        active,
    })
}

impl ProductData {
    /// Registro para guardar, con las claves de búsqueda y orden.
    pub fn to_record(&self) -> ProductRecord {
        ProductRecord {
            code: self.code.clone(),
            name: self.name.clone(),
            name_key: search_key(&self.name),
            search_text: search_text(&[Some(&self.name), self.code.as_deref()]),
            price_usd_cents: self.price_usd_cents,
            active: self.active,
        }
    }
}
