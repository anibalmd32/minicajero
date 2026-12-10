use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::{send, send_json};

pub const PATH: &str = "/api/v1/products";

pub fn harina() -> Value {
    json!({ "code": "har-001", "name": "  Harina   PAN 1kg ", "price_usd": 1.25, "stock": 10 })
}

pub async fn setup(pool: &PgPool) -> (Client, String) {
    let client = super::client_with(super::test_rocket(pool.clone())).await;
    let (token, _) = super::auth::activated_business(&client, pool, "a@b.co").await;
    (client, token)
}

pub async fn create(client: &Client, token: &str, body: Value) -> (Status, Value) {
    send_json(client, Method::Post, PATH, token, &body).await
}

pub async fn created(client: &Client, token: &str, body: Value) -> Value {
    let (status, product) = create(client, token, body).await;
    assert_eq!(status, Status::Created, "{product}");
    product
}

pub fn path_of(product: &Value) -> String {
    format!("{PATH}/{}", product["id"].as_str().expect("id"))
}

pub async fn update(client: &Client, token: &str, product: &Value, body: Value) -> (Status, Value) {
    send_json(client, Method::Put, &path_of(product), token, &body).await
}

pub async fn details(client: &Client, token: &str, body: Value) -> Value {
    let (status, response) = create(client, token, body).await;
    assert_eq!(status, Status::BadRequest, "{response}");
    response["details"].clone()
}

pub async fn list(client: &Client, token: &str, query: &str) -> (Status, Value) {
    send(client, Method::Get, &format!("{PATH}?{query}"), token).await
}

pub async fn names(client: &Client, token: &str, query: &str) -> Vec<String> {
    let (_, page) = list(client, token, query).await;
    let items = page["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| item["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

pub async fn by_code(client: &Client, token: &str, code: &str) -> (Status, Value) {
    let path = format!("{PATH}/by-code?code={}", super::customers::urlencode(code));
    send(client, Method::Get, &path, token).await
}
