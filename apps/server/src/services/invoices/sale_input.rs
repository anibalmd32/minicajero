//! Cuerpo de `POST /invoices`, igual a `validateSale` de 1.x: `payment_type` (`cash` o `credit`), `items` con
//! `product_id` y `quantity`, `customer_id` opcional salvo en fiado, `notes` opcional y, si los envió el
//! operador, `items[].unit_price_usd_cents`, `expected_rate` y `expected_tax_percent`.

use minicajero_domain::Decimal;
use minicajero_domain::validation::{DecimalOptions, StringOptions, Validator, is_missing};
use serde_json::Value;
use uuid::Uuid;

use super::format::{product_key, units};
use super::sale_lines::{MAX_LINE_QUANTITY, SaleLine, group_sale_lines, read_items};
use crate::errors::ApiError;
use crate::models::PaymentType;
use crate::scope::CustomerId;
use crate::services::inputs::as_object;

/// Mensaje general de los errores de una venta.
pub const SALE_ERROR_MESSAGE: &str = "Revisa los datos de la venta";
const NOTES_MAX_LENGTH: usize = 500;

/// Venta validada, antes de consultar productos, stock y tasa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleRequest {
    pub customer_id: Option<CustomerId>,
    pub payment_type: PaymentType,
    pub lines: Vec<SaleLine>,
    pub notes: Option<String>,
    pub expected_rate: Option<Decimal>,
    pub expected_tax_percent: Option<Decimal>,
}

fn read_customer_id(v: &mut Validator<'_>) -> Option<CustomerId> {
    let value = v.raw("customer_id");
    if is_missing(value) {
        return None;
    }
    let parsed = value
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text.trim()).ok());
    if parsed.is_none() {
        v.add_error("customer_id", "Identificador inválido");
    }
    parsed.map(CustomerId)
}

fn check_grouped(v: &mut Validator<'_>, lines: &[SaleLine]) {
    for line in lines.iter().filter(|line| line.quantity > MAX_LINE_QUANTITY) {
        let message = format!("Como máximo {} por producto", units(MAX_LINE_QUANTITY));
        v.add_error(&product_key(line.product_id), message);
    }
}

/// Valida y agrupa la venta. 400 con detalle por campo.
pub fn parse_sale(body: &Value) -> Result<SaleRequest, ApiError> {
    let body = as_object(body)?;
    let mut v = Validator::new(body);
    let payment_type = v.one_of("payment_type", PaymentType::ALL);
    let customer_id = read_customer_id(&mut v);
    let notes = v.optional_string("notes", &StringOptions::max(NOTES_MAX_LENGTH));
    let expected_rate = v.optional_non_negative_number("expected_rate", &DecimalOptions::default());
    let expected_tax_percent = v.optional_non_negative_number("expected_tax_percent", &DecimalOptions::default());
    let lines = group_sale_lines(&read_items(&mut v, body.get("items")));
    let payment_type = PaymentType::parse(payment_type).unwrap_or(PaymentType::Cash);
    if payment_type == PaymentType::Credit && !v.has("customer_id") {
        v.add_error("customer_id", "Para vender fiado debes indicar el cliente");
    }
    check_grouped(&mut v, &lines);
    v.finish_with(SALE_ERROR_MESSAGE)?;
    Ok(SaleRequest {
        customer_id,
        payment_type,
        lines,
        notes,
        expected_rate,
        expected_tax_percent,
    })
}
