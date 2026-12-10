#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use rocket::local::asynchronous::Client;
use serde_json::json;
use sqlx::PgPool;
use support::invoices::{
    assert_fields, invoice_count, product, sell, set_rate, set_settings, setup, sold, stock, update_product,
};

fn key(prefix: &str, id: &str) -> String {
    format!("{prefix}.{id}")
}

async fn change_everything_after_review(client: &Client, token: &str) -> (String, String) {
    set_rate(client, token, json!(40)).await;
    let pan = product(client, token, json!({ "name": "Pan", "price_usd": 1.5, "stock": 5 })).await;
    let leche = product(client, token, json!({ "name": "Leche", "price_usd": 2, "stock": 5 })).await;
    update_product(client, token, &pan, json!({ "name": "Pan", "price_usd": 3 })).await;
    set_rate(client, token, json!(50)).await;
    set_settings(client, token, json!({ "iva_percent": 16 })).await;
    (pan, leche)
}

#[sqlx::test]
async fn invoices_precios_tasa_o_iva_distintos_de_los_que_vio_el_operador_409(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (pan, leche) = change_everything_after_review(&client, &token).await;
    let body = json!({
        "payment_type": "cash", "expected_rate": 40, "expected_tax_percent": 0,
        "items": [
            { "product_id": pan, "quantity": 2, "unit_price_usd_cents": 150 },
            { "product_id": leche, "quantity": 1, "unit_price_usd_cents": 200 }
        ]
    });
    let (status, error) = sell(&client, &token, &body).await;
    assert_eq!(status, Status::Conflict);
    assert!(error["error"].as_str().expect("mensaje").contains("confirma de nuevo"));
    let expected = json!({
        key("prices", &pan): "Pan: el precio cambió de $ 1,50 a $ 3,00",
        "rate": "La tasa vigente ahora es Bs 50,00 por $",
        "tax_percent": "El IVA configurado ahora es 16,00 %"
    });
    assert_eq!(error["details"], expected);
    assert_eq!((stock(&client, &token, &pan).await, invoice_count(&pool).await), (5, 0));
}

#[sqlx::test]
async fn invoices_con_los_valores_vigentes_confirmados_la_venta_se_registra(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (pan, _) = change_everything_after_review(&client, &token).await;
    let body = json!({
        "payment_type": "cash", "expected_rate": 50, "expected_tax_percent": 16,
        "items": [{ "product_id": pan, "quantity": 2, "unit_price_usd_cents": 300 }]
    });
    let invoice = sold(&client, &token, &body).await;
    assert_fields(
        &invoice,
        json!({ "rate": 50, "tax_percent": 16, "subtotal_usd_cents": 600 }),
    );
}
