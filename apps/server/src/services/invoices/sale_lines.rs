//! Líneas de una venta: lectura con detalle por campo (`items[0].quantity`) y agrupación por producto.

use minicajero_domain::money::format_count;
use minicajero_domain::validation::{REQUIRED_MESSAGE, Validator, is_missing};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::scope::ProductId;

/// Máximo de líneas por factura.
pub const MAX_SALE_LINES: usize = 200;
/// Máximo de unidades de un producto en una factura.
pub const MAX_LINE_QUANTITY: i64 = 1_000_000;

/// Línea pedida (ya agrupada por producto), con el precio unitario que vio el operador si lo envió.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaleLine {
    pub product_id: ProductId,
    pub quantity: i64,
    pub expected_price_usd_cents: Option<i64>,
}

fn integer_of(value: &Value) -> Option<i64> {
    let number = value.as_number()?;
    number.as_i64().or_else(|| {
        let float_text = number.to_string();
        float_text
            .strip_suffix(".0")
            .and_then(|whole| whole.parse::<i64>().ok())
    })
}

fn read_product_id(v: &mut Validator<'_>, entry: &Map<String, Value>, index: usize) -> Option<ProductId> {
    let key = format!("items[{index}].product_id");
    let value = entry.get("product_id");
    if is_missing(value) {
        v.add_error(&key, REQUIRED_MESSAGE);
        return None;
    }
    let parsed = value
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text.trim()).ok());
    if parsed.is_none() {
        v.add_error(&key, "Identificador inválido");
    }
    parsed.map(ProductId)
}

fn read_quantity(v: &mut Validator<'_>, entry: &Map<String, Value>, index: usize) -> Option<i64> {
    let key = format!("items[{index}].quantity");
    let value = entry.get("quantity");
    if is_missing(value) {
        v.add_error(&key, REQUIRED_MESSAGE);
        return None;
    }
    let Some(quantity) = value.and_then(integer_of) else {
        v.add_error(&key, "Debe ser un número entero");
        return None;
    };
    if !(1..=MAX_LINE_QUANTITY).contains(&quantity) {
        let max = format_count(MAX_LINE_QUANTITY);
        v.add_error(&key, format!("Debe ser un entero entre 1 y {max}"));
        return None;
    }
    Some(quantity)
}

fn read_expected_price(v: &mut Validator<'_>, entry: &Map<String, Value>, index: usize) -> Option<i64> {
    let value = entry.get("unit_price_usd_cents").filter(|value| !value.is_null())?;
    let price = integer_of(value).filter(|price| *price >= 0);
    if price.is_none() {
        let key = format!("items[{index}].unit_price_usd_cents");
        v.add_error(&key, "Debe ser un entero mayor o igual que 0");
    }
    price
}

fn read_line(v: &mut Validator<'_>, entry: &Value, index: usize) -> Option<SaleLine> {
    let Some(entry) = entry.as_object() else {
        v.add_error(
            &format!("items[{index}]"),
            "Cada línea debe indicar product_id y quantity",
        );
        return None;
    };
    let product_id = read_product_id(v, entry, index);
    let quantity = read_quantity(v, entry, index);
    let expected_price_usd_cents = read_expected_price(v, entry, index);
    Some(SaleLine {
        product_id: product_id?,
        quantity: quantity?,
        expected_price_usd_cents,
    })
}

/// Lee `items`: al menos una línea y como máximo 200.
pub fn read_items(v: &mut Validator<'_>, raw: Option<&Value>) -> Vec<SaleLine> {
    let entries = match raw {
        None | Some(Value::Null) => None,
        Some(Value::Array(entries)) if entries.is_empty() => None,
        Some(Value::Array(entries)) => Some(entries),
        Some(_) => {
            v.add_error("items", "Debe ser una lista de productos");
            return Vec::new();
        }
    };
    let Some(entries) = entries else {
        v.add_error("items", "Agrega al menos un producto");
        return Vec::new();
    };
    if entries.len() > MAX_SALE_LINES {
        v.add_error("items", format!("Como máximo {MAX_SALE_LINES} líneas por venta"));
        return Vec::new();
    }
    let lines = entries.iter().enumerate();
    lines.filter_map(|(index, entry)| read_line(v, entry, index)).collect()
}

/// Une las líneas de un mismo producto sumando cantidades, en el orden de la primera aparición y con el primer
/// precio esperado indicado.
pub fn group_sale_lines(lines: &[SaleLine]) -> Vec<SaleLine> {
    let mut grouped: Vec<SaleLine> = Vec::with_capacity(lines.len());
    for line in lines {
        match grouped.iter_mut().find(|current| current.product_id == line.product_id) {
            Some(current) => {
                current.quantity += line.quantity;
                current.expected_price_usd_cents = current.expected_price_usd_cents.or(line.expected_price_usd_cents);
            }
            None => grouped.push(*line),
        }
    }
    grouped
}
