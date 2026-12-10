#![allow(clippy::expect_used, clippy::panic, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::scope::{BusinessId, BusinessScope, DeviceId, InvoiceId};
use minicajero_server::services::invoices::{create_invoice, parse_sale, void_invoice};
use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body, send};
use support::invoices::{cash_sale, id_of, product, set_rate, setup, sold, stock};
use support::live::LiveServer;
use support::ws::{Frame, WsClient};

#[sqlx::test]
async fn invoice_void_dos_anulaciones_simultaneas_devuelven_el_stock_una_vez(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&pan, 3)).await;
    let path = format!("/api/v1/invoices/{}/void", id_of(&invoice));
    let (first, second) = rocket::tokio::join!(
        send(&client, Method::Post, &path, &token),
        send(&client, Method::Post, &path, &token)
    );
    let mut statuses = [first.0, second.0];
    statuses.sort_by_key(|status| status.code);
    assert_eq!(statuses, [Status::Ok, Status::Conflict]);
    assert_eq!(stock(&client, &token, &pan).await, 5);
}

fn uuid_at(body: &Value, path: &[&str]) -> uuid::Uuid {
    let value = path.iter().fold(body, |value, key| &value[*key]);
    value.as_str().expect("id").parse().expect("uuid")
}

fn scope_of(activated: &Value) -> BusinessScope {
    let business = BusinessId(uuid_at(activated, &["session", "business", "id"]));
    BusinessScope::for_device(business, DeviceId(uuid_at(activated, &["session", "device", "id"])))
}

async fn next_event(socket: &mut WsClient) -> Value {
    let Frame::Text(message) = socket.next(Duration::from_secs(2)).await else {
        panic!("se esperaba un evento");
    };
    message["event"].clone()
}

async fn socket_for(server: &LiveServer, token: &str) -> WsClient {
    let bearer = format!("Bearer {token}");
    let headers = [("Authorization", bearer.as_str())];
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &headers)
        .await
        .expect("conexión");
    assert_eq!(socket.next_text().await["type"], "ready");
    socket
}

fn summary(event: &Value) -> (Value, Value, Value) {
    let payload = &event["payload"];
    (
        event["type"].clone(),
        payload["status"].clone(),
        payload["reason"].clone(),
    )
}

#[sqlx::test]
async fn invoice_void_otro_dispositivo_recibe_invoice_voided_y_un_stock_moved_por_linea(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (owner, activated) = activated_business(&client, &pool, "a@b.co").await;
    let (_, phone) = login(&client, &login_body("a@b.co", PASSWORD, "android")).await;
    set_rate(&client, &owner, json!(40)).await;
    let pan = product(&client, &owner, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let queso = product(&client, &owner, json!({ "name": "Queso", "price_usd": 2, "stock": 5 })).await;
    let (scope, server) = (scope_of(&activated), LiveServer::start(&pool).await);
    let items = json!([{ "product_id": pan, "quantity": 1 }, { "product_id": queso, "quantity": 2 }]);
    let sale = parse_sale(&json!({ "payment_type": "cash", "items": items })).expect("venta");
    let created = create_invoice(&pool, &server.bus, &scope, &sale, None).await;
    let id = InvoiceId(uuid_at(&created.expect("factura").body, &["id"]));
    let mut socket = socket_for(&server, phone["token"].as_str().expect("token")).await;
    void_invoice(&pool, &server.bus, &scope, id, None, None)
        .await
        .expect("anulación");
    let mut seen = Vec::new();
    for _ in 0..3 {
        seen.push(summary(&next_event(&mut socket).await));
    }
    let moved = (json!("stock.moved"), Value::Null, json!("void"));
    assert_eq!(
        seen,
        [
            (json!("invoice.voided"), json!("void"), Value::Null),
            moved.clone(),
            moved
        ]
    );
}

#[sqlx::test]
async fn invoice_void_una_factura_de_otro_negocio_responde_404(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    set_rate(&client, &token_a, json!(40)).await;
    let pan = product(&client, &token_a, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token_a, &cash_sale(&pan, 1)).await;
    let (token_b, _) = activated_business(&client, &pool, "b@b.co").await;
    let path = format!("/api/v1/invoices/{}/void", id_of(&invoice));
    assert_eq!(send(&client, Method::Post, &path, &token_b).await.0, Status::NotFound);
    assert_eq!(stock(&client, &token_a, &pan).await, 4);
}
