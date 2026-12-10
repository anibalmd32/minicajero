use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

pub const PATH: &str = "/api/v1/settings";

pub async fn setup(pool: &PgPool) -> (Client, String) {
    let client = super::client_with(super::test_rocket(pool.clone())).await;
    let (token, _) = super::auth::activated_business(&client, pool, "a@b.co").await;
    (client, token)
}

pub async fn put(client: &Client, token: &str, body: Value) -> (Status, Value) {
    super::auth::send_json(client, Method::Put, PATH, token, &body).await
}

pub async fn get(client: &Client, token: &str) -> Value {
    let (status, body) = super::auth::send(client, Method::Get, PATH, token).await;
    assert_eq!(status, Status::Ok);
    body
}

pub async fn details(client: &Client, token: &str, body: Value) -> Value {
    let (status, response) = put(client, token, body).await;
    assert_eq!(status, Status::BadRequest, "{response}");
    assert_eq!(response["error"], "Revisa los datos de la configuración");
    response["details"].clone()
}

pub async fn settings_events(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar("SELECT payload FROM business_events WHERE type = 'settings.changed' ORDER BY seq")
        .fetch_all(pool)
        .await
        .expect("eventos")
}

pub fn valid_settings() -> Value {
    json!({
        "business_name": "  Bodega La Esquina ",
        "business_rif": "j-12345678-9",
        "business_address": "Av. Principal, Caracas",
        "business_phone": "0412-1234567",
        "iva_percent": 16,
        "display_currency": "VES",
        "low_stock_threshold": 8
    })
}
