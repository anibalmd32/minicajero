#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{send, send_json};
use support::invoices::{assert_fields, cash_sale, id_of, product, set_rate, setup, sold, stock, update_product};

async fn void(client: &Client, token: &str, invoice: &Value, body: Value) -> (Status, Value) {
    let path = format!("/api/v1/invoices/{}/void", id_of(invoice));
    send_json(client, Method::Post, &path, token, &body).await
}

#[sqlx::test]
async fn invoice_void_anula_guarda_fecha_y_motivo_y_devuelve_el_stock(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let harina = json!({ "name": "Harina", "price_usd": 1, "stock": 10 });
    let harina = product(&client, &token, harina).await;
    let arroz = product(&client, &token, json!({ "name": "Arroz", "price_usd": 2, "stock": 5 })).await;
    let items = json!([{ "product_id": harina, "quantity": 4 }, { "product_id": arroz, "quantity": 5 }]);
    let invoice = sold(&client, &token, &json!({ "payment_type": "cash", "items": items })).await;
    let stocks = (
        stock(&client, &token, &harina).await,
        stock(&client, &token, &arroz).await,
    );
    assert_eq!(stocks, (6, 0));
    let (status, voided) = void(&client, &token, &invoice, json!({ "reason": "  Error  de cobro " })).await;
    assert_eq!(status, Status::Ok, "{voided}");
    let expected = json!({
        "status": "void", "void_reason": "Error de cobro", "refund_usd_cents": 0, "refund_bs_cents": 0,
        "warning": null, "total_usd_cents": 1400, "balance_usd_cents": 0
    });
    assert_fields(&voided, expected);
    assert!(voided["voided_at"].as_str().expect("fecha").starts_with("20"));
    let stocks = (
        stock(&client, &token, &harina).await,
        stock(&client, &token, &arroz).await,
    );
    assert_eq!(stocks, (10, 5));
}

#[sqlx::test]
async fn invoice_void_registra_el_movimiento_de_cada_producto(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let arroz = product(&client, &token, json!({ "name": "Arroz", "price_usd": 2, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&arroz, 5)).await;
    void(&client, &token, &invoice, json!({})).await;
    let path = format!("/api/v1/products/{arroz}/stock-movements");
    let movement = send(&client, Method::Get, &path, &token).await.1["items"][0].clone();
    let expected = json!({ "delta": 5, "stock_after": 5, "reason": "void", "invoice_id": invoice["id"] });
    assert_fields(&movement, expected);
}

#[sqlx::test]
async fn invoice_void_devuelve_el_stock_aunque_el_producto_se_desactive_o_ajuste(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&pan, 2)).await;
    let path = format!("/api/v1/products/{pan}/stock");
    send_json(
        &client,
        Method::Patch,
        &path,
        &token,
        &json!({ "set": 0, "reason": "Merma" }),
    )
    .await;
    update_product(
        &client,
        &token,
        &pan,
        json!({ "name": "Pan", "price_usd": 1, "active": false }),
    )
    .await;
    assert_eq!(void(&client, &token, &invoice, json!({})).await.0, Status::Ok);
    assert_eq!(stock(&client, &token, &pan).await, 2);
}

#[sqlx::test]
async fn invoice_void_409_si_ya_estaba_anulada_y_404_si_no_existe(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&pan, 2)).await;
    void(&client, &token, &invoice, json!({})).await;
    let (status, error) = void(&client, &token, &invoice, json!({})).await;
    assert_eq!(
        (status, error["error"].clone()),
        (Status::Conflict, json!("La factura #1 ya está anulada"))
    );
    assert_eq!(stock(&client, &token, &pan).await, 5);
    let missing = json!({ "id": "0193c8a0-0000-7000-8000-000000000999" });
    assert_eq!(void(&client, &token, &missing, json!({})).await.0, Status::NotFound);
}

#[sqlx::test]
async fn invoice_void_valida_el_motivo_y_no_reutiliza_numeros(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 10 })).await;
    sold(&client, &token, &cash_sale(&pan, 1)).await;
    let second = sold(&client, &token, &cash_sale(&pan, 1)).await;
    let (status, error) = void(&client, &token, &second, json!({ "reason": "x".repeat(201) })).await;
    assert_eq!(status, Status::BadRequest);
    assert_eq!(
        error["details"],
        json!({ "reason": "Debe tener como máximo 200 caracteres" })
    );
    void(&client, &token, &second, json!({})).await;
    assert_eq!(sold(&client, &token, &cash_sale(&pan, 1)).await["number"], 3);
}

#[sqlx::test]
async fn invoice_void_reintento_con_la_misma_clave_devuelve_la_misma_respuesta(pool: PgPool) {
    use support::keyed::{new_key, send_keyed};
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&pan, 2)).await;
    let (path, key, body) = (
        format!("/api/v1/invoices/{}/void", id_of(&invoice)),
        new_key(),
        json!({}),
    );
    let first = send_keyed(&client, Method::Post, &path, &token, &key, Some(&body)).await;
    let again = send_keyed(&client, Method::Post, &path, &token, &key, Some(&body)).await;
    assert_eq!(
        (first.status, again.status, again.replayed),
        (Status::Ok, Status::Ok, true)
    );
    assert_eq!(stock(&client, &token, &pan).await, 5);
}
