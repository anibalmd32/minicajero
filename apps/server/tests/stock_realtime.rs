#![allow(clippy::expect_used, clippy::panic, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::scope::{BusinessId, BusinessScope, DeviceId, ProductId};
use minicajero_server::services::stock::{StockAdjustment, adjust_stock};
use rocket::http::Status;
use serde_json::Value;
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body};
use support::live::LiveServer;
use support::ws::{Frame, WsClient};

fn id_at(body: &Value, path: &[&str]) -> uuid::Uuid {
    let value = path.iter().fold(body, |value, key| &value[*key]);
    value.as_str().expect("id").parse().expect("uuid")
}

/// Negocio con un producto (stock 10): alcance del dueño, token de un teléfono y el producto.
async fn owner_phone_and_product(pool: &PgPool) -> (BusinessScope, String, Value) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (owner, activated) = activated_business(&client, pool, "a@b.co").await;
    let (status, phone) = login(&client, &login_body("a@b.co", PASSWORD, "android")).await;
    assert_eq!(status, Status::Created);
    let product = support::stock::product_with_stock(&client, &owner, "Pan", 10).await;
    let business = BusinessId(id_at(&activated, &["session", "business", "id"]));
    let device = DeviceId(id_at(&activated, &["session", "device", "id"]));
    let phone_token = phone["token"].as_str().expect("token").to_owned();
    (BusinessScope::for_device(business, device), phone_token, product)
}

#[sqlx::test]
async fn stock_otro_dispositivo_recibe_stock_moved_tras_un_ajuste(pool: PgPool) {
    let (scope, phone, product) = owner_phone_and_product(&pool).await;
    let server = LiveServer::start(&pool).await;
    let bearer = format!("Bearer {phone}");
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &[("Authorization", &bearer)])
        .await
        .expect("conexión");
    assert_eq!(socket.next_text().await["type"], "ready");
    let adjustment = StockAdjustment::Delta { delta: -3, note: None };
    let product_id = ProductId(id_at(&product, &["id"]));
    adjust_stock(&pool, &server.bus, &scope, product_id, &adjustment, None)
        .await
        .expect("ajuste");
    let Frame::Text(message) = socket.next(Duration::from_secs(2)).await else {
        panic!("se esperaba un evento");
    };
    let payload = &message["event"]["payload"];
    assert_eq!(message["event"]["type"], "stock.moved");
    assert_eq!(
        (payload["delta"].clone(), payload["stock_after"].clone()),
        ((-3).into(), 7.into())
    );
    assert_eq!(
        (payload["product_name"].clone(), payload["device_name"].clone()),
        ("Pan".into(), "Caja 1".into())
    );
    assert_eq!(payload["reason"], "adjustment");
}
