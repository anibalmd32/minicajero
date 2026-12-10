#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::invoices::{cash_sale, get, invoice_count, product, sell, set_rate, setup, stock};

const MISSING: &str = "0193c8a0-0000-7000-8000-000000000999";

fn key(prefix: &str, id: &str) -> String {
    format!("{prefix}.{id}")
}

#[sqlx::test]
async fn invoices_cliente_inexistente_es_400(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let mut body = cash_sale(&pan, 1);
    body["customer_id"] = json!(MISSING);
    let (status, error) = sell(&client, &token, &body).await;
    assert_eq!(status, Status::BadRequest);
    assert_eq!(error["details"], json!({ "customer_id": "El cliente no existe" }));
}

#[sqlx::test]
async fn invoices_fiado_sin_cliente_se_rechaza_sin_tocar_el_stock(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let body = json!({ "payment_type": "credit", "items": [{ "product_id": pan, "quantity": 1 }] });
    let (status, error) = sell(&client, &token, &body).await;
    assert_eq!(status, Status::BadRequest);
    assert_eq!(
        error["details"],
        json!({ "customer_id": "Para vender fiado debes indicar el cliente" })
    );
    assert_eq!((stock(&client, &token, &pan).await, invoice_count(&pool).await), (5, 0));
}

#[sqlx::test]
async fn invoices_stock_insuficiente_409_con_el_disponible_y_nada_cambia(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let harina = product(&client, &token, json!({ "name": "Harina", "price_usd": 1, "stock": 3 })).await;
    let arroz = product(&client, &token, json!({ "name": "Arroz", "price_usd": 1, "stock": 0 })).await;
    let azucar = json!({ "name": "Azúcar", "price_usd": 1, "stock": 10 });
    let azucar = product(&client, &token, azucar).await;
    let lines = [(&harina, 2), (&azucar, 1), (&harina, 2), (&arroz, 1)];
    let items: Vec<Value> = lines
        .iter()
        .map(|(id, q)| json!({ "product_id": id, "quantity": q }))
        .collect();
    let (status, error) = sell(&client, &token, &json!({ "payment_type": "cash", "items": items })).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        error["error"],
        "Stock insuficiente: Harina (disponible 3), Arroz (disponible 0)"
    );
    let expected = json!({
        key("products", &harina): "Harina: disponible 3 unidades, solicitado 4 unidades",
        key("products", &arroz): "Arroz: disponible 0 unidades, solicitado 1 unidad"
    });
    assert_eq!(error["details"], expected);
    let stocks = [&harina, &arroz, &azucar].map(|id| stock(&client, &token, id));
    assert_eq!(rocket::futures::future::join_all(stocks).await, [3, 0, 10]);
    assert_eq!(invoice_count(&pool).await, 0);
}

#[sqlx::test]
async fn invoices_productos_inexistentes_400_o_desactivados_409(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let viejo = product(
        &client,
        &token,
        json!({ "name": "Viejo", "price_usd": 1, "stock": 5, "active": false }),
    )
    .await;
    let (status, missing) = sell(&client, &token, &cash_sale(MISSING, 1)).await;
    assert_eq!(status, Status::BadRequest);
    assert_eq!(
        missing["details"],
        json!({ key("products", MISSING): format!("El producto {MISSING} no existe") })
    );
    let (status, inactive) = sell(&client, &token, &cash_sale(&viejo, 1)).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        inactive["details"],
        json!({ key("products", &viejo): "Viejo está desactivado" })
    );
    assert_eq!(stock(&client, &token, &viejo).await, 5);
}

#[sqlx::test]
async fn invoices_sin_tasa_409_con_mensaje_claro_y_nada_cambia(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let (status, error) = sell(&client, &token, &cash_sale(&pan, 1)).await;
    assert_eq!(status, Status::Conflict);
    assert!(
        error["error"]
            .as_str()
            .expect("mensaje")
            .contains("no se puede vender sin tasa")
    );
    assert_eq!((stock(&client, &token, &pan).await, invoice_count(&pool).await), (5, 0));
}

#[sqlx::test]
async fn invoices_404_para_factura_inexistente(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (status, error) = get(&client, &token, MISSING).await;
    assert_eq!(
        (status, error["error"].clone()),
        (Status::NotFound, json!("Factura no encontrada"))
    );
}
