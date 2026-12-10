//! Plan de importación: UUID nuevos con el mapa de identificadores de 1.x, claves de búsqueda recalculadas con el
//! dominio y filas listas para insertar como JSON. Nada se recalcula de los montos.

use std::collections::HashMap;

use minicajero_domain::text::{search_key, search_text};
use serde_json::{Value, json};
use uuid::Uuid;

use super::model::{LegacyCustomer, LegacyData, LegacyInvoice, LegacyProduct};
use super::movements::movement_rows;

/// Filas listas para insertar y el stock final esperado de cada producto.
#[derive(Debug, Clone, Default)]
pub struct ImportPlan {
    pub customers: Vec<Value>,
    pub products: Vec<Value>,
    pub stocks: Vec<Value>,
    pub invoices: Vec<Value>,
    pub items: Vec<Value>,
    pub payments: Vec<Value>,
    pub movements: Vec<Value>,
    pub last_invoice_number: i64,
}

/// Identificadores nuevos por id de 1.x.
pub struct IdMaps {
    pub customers: HashMap<i64, Uuid>,
    pub products: HashMap<i64, Uuid>,
    pub invoices: HashMap<i64, Uuid>,
    pub invoice_numbers: HashMap<i64, Uuid>,
}

fn new_ids<T>(rows: &[T], id: impl Fn(&T) -> i64) -> HashMap<i64, Uuid> {
    rows.iter().map(|row| (id(row), Uuid::now_v7())).collect()
}

fn customer_row(customer: &LegacyCustomer, id: Uuid) -> Value {
    json!({
        "id": id, "first_name": customer.first_name, "last_name": customer.last_name,
        "first_name_key": search_key(&customer.first_name), "last_name_key": search_key(&customer.last_name),
        "search_text": search_text(&[Some(&customer.first_name), Some(&customer.last_name)]),
        "doc_type": customer.doc_type.to_uppercase(), "doc_number": customer.doc_number, "phone": customer.phone,
        "created_at": customer.created_at, "updated_at": customer.updated_at
    })
}

fn product_row(product: &LegacyProduct, id: Uuid) -> Value {
    let code = product.code.as_ref().map(|code| code.to_uppercase());
    json!({
        "id": id, "code": code, "name": product.name, "name_key": search_key(&product.name),
        "search_text": search_text(&[Some(&product.name), code.as_deref()]), "price_usd_cents": product.price_usd_cents,
        "active": product.active, "created_at": product.created_at, "updated_at": product.updated_at
    })
}

fn invoice_row(invoice: &LegacyInvoice, maps: &IdMaps) -> Value {
    let [subtotal_usd, tax_usd, total_usd, subtotal_bs, tax_bs, total_bs] = invoice.amounts;
    json!({
        "id": maps.invoices.get(&invoice.id), "number": invoice.number,
        "customer_id": invoice.customer_id.and_then(|id| maps.customers.get(&id)), "status": invoice.status,
        "payment_type": invoice.payment_type, "rate": invoice.rate,
        "tax_percent": invoice.tax_percent, "subtotal_usd": subtotal_usd, "tax_usd": tax_usd,
        "total_usd": total_usd, "subtotal_bs": subtotal_bs, "tax_bs": tax_bs, "total_bs": total_bs, "notes": invoice.notes,
        "created_at": invoice.created_at, "voided_at": invoice.voided_at, "void_reason": invoice.void_reason
    })
}

fn maps(data: &LegacyData) -> IdMaps {
    let invoices = new_ids(&data.invoices, |invoice| invoice.id);
    let numbers = data
        .invoices
        .iter()
        .filter_map(|i| invoices.get(&i.id).map(|id| (i.number, *id)))
        .collect();
    IdMaps {
        customers: new_ids(&data.customers, |customer| customer.id),
        products: new_ids(&data.products, |product| product.id),
        invoices,
        invoice_numbers: numbers,
    }
}

/// Arma el plan completo a partir del respaldo leído.
pub fn plan(data: &LegacyData) -> ImportPlan {
    let maps = maps(data);
    let products = data
        .products
        .iter()
        .filter_map(|p| maps.products.get(&p.id).map(|id| (p, *id)));
    let (products, stocks): (Vec<Value>, Vec<Value>) = products
        .map(|(p, id)| (product_row(p, id), json!({ "id": id, "stock": p.stock })))
        .unzip();
    let customers = data
        .customers
        .iter()
        .filter_map(|c| maps.customers.get(&c.id).map(|id| customer_row(c, *id)));
    ImportPlan {
        customers: customers.collect(),
        products,
        stocks,
        invoices: data
            .invoices
            .iter()
            .map(|invoice| invoice_row(invoice, &maps))
            .collect(),
        items: super::lines::item_rows(&data.items, &maps),
        payments: super::lines::payment_rows(&data.payments, &maps),
        movements: movement_rows(&data.movements, &maps),
        last_invoice_number: data.invoices.iter().map(|invoice| invoice.number).max().unwrap_or(0),
    }
}
