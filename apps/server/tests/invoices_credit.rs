#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::json;
use sqlx::PgPool;
use support::invoices::{
    assert_fields, cash_sale, credit_sale, customer, get, id_of, product, set_rate, set_settings, setup, sold, stock,
    update_product,
};

#[sqlx::test]
async fn invoices_fiado_queda_pendiente_y_suma_a_la_deuda_del_cliente(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let ana = customer(&client, &token, "12345678", "Ana", "Pérez").await;
    let queso = product(&client, &token, json!({ "name": "Queso", "price_usd": 5, "stock": 3 })).await;
    let invoice = sold(&client, &token, &credit_sale(&ana, &queso, 2)).await;
    let expected = json!({
        "status": "pending", "payment_type": "credit", "customer_id": ana, "total_usd_cents": 1000,
        "total_bs_cents": 40_000, "balance_usd_cents": 1000
    });
    assert_fields(&invoice, expected);
    let customer = json!({ "id": ana, "document": "V-12345678", "balance_usd_cents": 1000 });
    assert_fields(&invoice["customer"], customer);
}

#[sqlx::test]
async fn invoices_contado_admite_cliente_opcional(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let ana = customer(&client, &token, "12345678", "Ana", "Pérez").await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let mut body = cash_sale(&pan, 1);
    body["customer_id"] = json!(ana);
    let invoice = sold(&client, &token, &body).await;
    assert_fields(
        &invoice,
        json!({ "status": "paid", "customer_id": ana, "balance_usd_cents": 0 }),
    );
}

#[sqlx::test]
async fn invoices_vender_exactamente_el_stock_lo_deja_en_cero(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let harina = product(&client, &token, json!({ "name": "Harina", "price_usd": 1, "stock": 3 })).await;
    sold(&client, &token, &cash_sale(&harina, 3)).await;
    assert_eq!(stock(&client, &token, &harina).await, 0);
}

#[sqlx::test]
async fn invoices_el_snapshot_no_cambia_aunque_cambien_precio_nombre_tasa_o_iva(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&pan, 2)).await;
    update_product(&client, &token, &pan, json!({ "name": "Pan francés", "price_usd": 3 })).await;
    set_rate(&client, &token, json!(50)).await;
    set_settings(&client, &token, json!({ "iva_percent": 16 })).await;
    let (status, again) = get(&client, &token, &id_of(&invoice)).await;
    assert_eq!(status, Status::Ok);
    let expected = json!({ "rate": 40, "tax_percent": 0, "total_usd_cents": 200, "total_bs_cents": 8000 });
    assert_fields(&again, expected);
    let item = json!({ "product_name": "Pan", "unit_price_usd_cents": 100, "line_total_bs_cents": 8000 });
    assert_fields(&again["items"][0], item);
}

#[sqlx::test]
async fn invoices_numeracion_correlativa_por_negocio(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 10 })).await;
    for number in 1..=3 {
        assert_eq!(
            sold(&client, &token, &cash_sale(&pan, 1)).await["number"],
            json!(number)
        );
    }
}
