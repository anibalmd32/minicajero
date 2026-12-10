//! Líneas de factura y abonos del plan de importación.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::model::{LegacyItem, LegacyPayment};
use super::plan::IdMaps;

/// Líneas numeradas desde 1 dentro de cada factura, en el orden de 1.x.
pub fn item_rows(items: &[LegacyItem], maps: &IdMaps) -> Vec<Value> {
    let mut next_line: HashMap<i64, i64> = HashMap::new();
    let row = |item: &LegacyItem| {
        let line = next_line.entry(item.invoice_id).or_insert(0);
        *line += 1;
        let [unit_usd, unit_bs, line_usd, line_bs] = item.amounts;
        json!({
            "invoice_id": maps.invoices.get(&item.invoice_id), "line_number": *line,
            "product_id": maps.products.get(&item.product_id), "product_name": item.product_name,
            "quantity": item.quantity, "unit_usd": unit_usd, "unit_bs": unit_bs, "line_usd": line_usd, "line_bs": line_bs
        })
    };
    items.iter().map(row).collect()
}

/// Abonos con su factura nueva, montos, moneda y tasa originales.
pub fn payment_rows(payments: &[LegacyPayment], maps: &IdMaps) -> Vec<Value> {
    let row = |payment: &LegacyPayment| {
        json!({
            "invoice_id": maps.invoices.get(&payment.invoice_id), "amount_usd": payment.amount_usd_cents,
            "amount_bs": payment.amount_bs_cents, "currency": payment.currency,
            "rate": payment.rate, "notes": payment.notes, "created_at": payment.created_at
        })
    };
    payments.iter().map(row).collect()
}
