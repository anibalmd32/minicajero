#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Method;
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::send;
use support::invoices::{assert_fields, product, set_rate, set_settings, setup, sold, stock};

async fn sell_mixed_cash_sale(client: &Client, token: &str) -> (Value, String, String) {
    set_rate(client, token, json!(36.5)).await;
    set_settings(client, token, json!({ "iva_percent": 16 })).await;
    let harina = json!({ "code": "HAR-1", "name": "Harina PAN", "price_usd": 1.25, "stock": 10 });
    let harina = product(client, token, harina).await;
    let arroz = product(client, token, json!({ "name": "Arroz", "price_usd": 0.99, "stock": 5 })).await;
    let body = json!({
        "payment_type": "cash",
        "items": [
            { "product_id": harina, "quantity": 2 },
            { "product_id": arroz, "quantity": 1 },
            { "product_id": harina, "quantity": 1 }
        ],
        "notes": "Mostrador"
    });
    (sold(client, token, &body).await, harina, arroz)
}

#[sqlx::test]
async fn invoices_contado_snapshot_con_tasa_e_iva_vigentes_y_pagada(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (invoice, _, _) = sell_mixed_cash_sale(&client, &token).await;
    let expected = json!({
        "number": 1, "status": "paid", "payment_type": "cash", "customer_id": null, "customer": null,
        "rate": 36.5, "tax_percent": 16, "subtotal_usd_cents": 474, "tax_usd_cents": 76, "total_usd_cents": 550,
        "subtotal_bs_cents": 13_688 + 3614, "tax_bs_cents": 2768, "total_bs_cents": 17_302 + 2768,
        "notes": "Mostrador", "voided_at": null, "payments_usd_cents": 0, "payments_bs_cents": 0,
        "balance_usd_cents": 0, "items_count": 2
    });
    assert_fields(&invoice, expected);
}

#[sqlx::test]
async fn invoices_contado_lineas_agrupadas_y_stock_descontado_con_movimiento(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (invoice, harina, arroz) = sell_mixed_cash_sale(&client, &token).await;
    let items = invoice["items"].as_array().expect("líneas");
    assert_eq!(items.len(), 2);
    let first = json!({
        "product_id": harina, "product_code": "HAR-1", "product_name": "Harina PAN", "quantity": 3,
        "unit_price_usd_cents": 125, "unit_price_bs_cents": 4563, "line_total_usd_cents": 375,
        "line_total_bs_cents": 13_688
    });
    assert_fields(&items[0], first);
    assert_fields(
        &items[1],
        json!({ "product_id": arroz, "unit_price_usd_cents": 99, "line_total_bs_cents": 3614 }),
    );
    assert_eq!(
        (
            stock(&client, &token, &harina).await,
            stock(&client, &token, &arroz).await
        ),
        (7, 4)
    );
    let path = format!("/api/v1/products/{harina}/stock-movements");
    let movement = send(&client, Method::Get, &path, &token).await.1["items"][0].clone();
    let expected = json!({ "delta": -3, "stock_after": 7, "reason": "sale", "invoice_id": invoice["id"], "invoice_number": invoice["number"] });
    assert_fields(&movement, expected);
}
