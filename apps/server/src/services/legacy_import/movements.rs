//! Movimientos de stock de 1.x: el motivo se deduce del texto libre. «Venta factura #N» → `sale` con su factura;
//! «Anulación factura #N» → `void`; «Stock inicial» → `initial`; el resto → `adjustment` con el texto en la nota.

use serde_json::{Value, json};
use uuid::Uuid;

use super::model::LegacyMovement;
use super::plan::IdMaps;

const NOTE_MAX_CHARS: usize = 200;

fn invoice_number(text: &str, prefix: &str) -> Option<i64> {
    text.strip_prefix(prefix)?.trim().parse().ok()
}

/// Motivo, nota y factura de un texto de 1.x.
pub fn classify(reason: Option<&str>, maps: &IdMaps) -> (&'static str, Option<String>, Option<Uuid>) {
    let Some(text) = reason.map(str::trim).filter(|text| !text.is_empty()) else {
        return ("adjustment", None, None);
    };
    let invoice = |prefix| invoice_number(text, prefix).and_then(|number| maps.invoice_numbers.get(&number).copied());
    if let Some(id) = invoice("Venta factura #") {
        return ("sale", None, Some(id));
    }
    if let Some(id) = invoice("Anulación factura #") {
        return ("void", None, Some(id));
    }
    if text == "Stock inicial" {
        return ("initial", None, None);
    }
    ("adjustment", Some(text.chars().take(NOTE_MAX_CHARS).collect()), None)
}

/// Movimientos con su producto nuevo, en el orden de 1.x.
pub fn movement_rows(movements: &[LegacyMovement], maps: &IdMaps) -> Vec<Value> {
    let row = |movement: &LegacyMovement| {
        let (reason, note, invoice_id) = classify(movement.reason.as_deref(), maps);
        json!({
            "product_id": maps.products.get(&movement.product_id), "delta": movement.delta,
            "stock_after": movement.stock_after, "reason": reason, "note": note, "invoice_id": invoice_id,
            "created_at": movement.created_at
        })
    };
    movements.iter().map(row).collect()
}
