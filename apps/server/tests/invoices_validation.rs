#![allow(clippy::expect_used)]

use minicajero_server::errors::ApiError;
use minicajero_server::services::invoices::parse_sale;
use serde_json::{Value, json};

const A: &str = "0193c8a0-0000-7000-8000-00000000000a";
const B: &str = "0193c8a0-0000-7000-8000-00000000000b";

fn details(body: Value) -> Value {
    match parse_sale(&body).expect_err("400") {
        ApiError::BadRequest { details, .. } => serde_json::to_value(details).expect("json"),
        other => panic!("se esperaba 400: {other:?}"),
    }
}

#[test]
fn invoices_agrupa_lineas_repetidas_en_el_orden_de_su_primera_aparicion() {
    let body = json!({
        "payment_type": "cash",
        "items": [{ "product_id": B, "quantity": 1 }, { "product_id": A, "quantity": 3 }, { "product_id": B, "quantity": 4 }],
        "notes": "  Entregar mañana "
    });
    let sale = parse_sale(&body).expect("venta");
    let lines: Vec<(String, i64)> = sale
        .lines
        .iter()
        .map(|l| (l.product_id.to_string(), l.quantity))
        .collect();
    assert_eq!(lines, [(B.to_owned(), 5), (A.to_owned(), 3)]);
    assert_eq!(sale.notes.as_deref(), Some("Entregar mañana"));
    assert_eq!(
        (sale.customer_id, sale.expected_rate, sale.expected_tax_percent),
        (None, None, None)
    );
}

#[test]
fn invoices_exige_cantidades_enteras_e_informa_el_campo_de_cada_linea() {
    let body = json!({
        "payment_type": "cash",
        "items": [
            { "product_id": A, "quantity": 0 }, { "product_id": A, "quantity": 1.5 },
            { "product_id": "x", "quantity": 1 }, { "quantity": -2 }, "nada"
        ]
    });
    let expected = json!({
        "items[0].quantity": "Debe ser un entero entre 1 y 1.000.000",
        "items[1].quantity": "Debe ser un número entero",
        "items[2].product_id": "Identificador inválido",
        "items[3].product_id": "Este campo es obligatorio",
        "items[3].quantity": "Debe ser un entero entre 1 y 1.000.000",
        "items[4]": "Cada línea debe indicar product_id y quantity"
    });
    assert_eq!(details(body), expected);
}

#[test]
fn invoices_exige_condicion_de_pago_y_al_menos_un_producto() {
    let empty = json!({ "payment_type": "Este campo es obligatorio", "items": "Agrega al menos un producto" });
    assert_eq!(details(json!({})), empty);
    let wrong = json!({
        "payment_type": "Valor no permitido. Opciones: cash, credit",
        "items": "Debe ser una lista de productos"
    });
    assert_eq!(details(json!({ "payment_type": "tarjeta", "items": {} })), wrong);
}

#[test]
fn invoices_fiado_sin_cliente_es_400_en_customer_id() {
    let body = json!({ "payment_type": "credit", "items": [{ "product_id": A, "quantity": 1 }] });
    assert_eq!(
        details(body),
        json!({ "customer_id": "Para vender fiado debes indicar el cliente" })
    );
}

#[test]
fn invoices_la_suma_agrupada_tampoco_puede_superar_el_maximo_por_producto() {
    let body = json!({
        "payment_type": "cash",
        "items": [{ "product_id": A, "quantity": 1_000_000 }, { "product_id": A, "quantity": 1 }]
    });
    let expected = json!({ format!("products.{A}"): "Como máximo 1.000.000 unidades por producto" });
    assert_eq!(details(body), expected);
}
