use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::{send, send_json};

pub const PATH: &str = "/api/v1/invoices";

pub async fn setup(pool: &PgPool) -> (Client, String) {
    super::products::setup(pool).await
}

pub async fn set_rate(client: &Client, token: &str, rate: Value) {
    let path = "/api/v1/exchange-rate/manual";
    let (status, body) = send_json(client, Method::Put, path, token, &json!({ "rate": rate })).await;
    assert_eq!(status, Status::Ok, "{body}");
}

pub async fn set_settings(client: &Client, token: &str, settings: Value) {
    let (status, body) = send_json(client, Method::Put, "/api/v1/settings", token, &settings).await;
    assert_eq!(status, Status::Ok, "{body}");
}

pub async fn product(client: &Client, token: &str, body: Value) -> String {
    let product = super::products::created(client, token, body).await;
    product["id"].as_str().expect("id").to_owned()
}

pub async fn update_product(client: &Client, token: &str, id: &str, body: Value) {
    let path = format!("/api/v1/products/{id}");
    let (status, response) = send_json(client, Method::Put, &path, token, &body).await;
    assert_eq!(status, Status::Ok, "{response}");
}

pub async fn customer(client: &Client, token: &str, doc: &str, first: &str, last: &str) -> String {
    let created = super::customers::person(client, token, first, last, doc).await;
    created["id"].as_str().expect("id").to_owned()
}

pub fn cash_sale(product_id: &str, quantity: i64) -> Value {
    json!({ "payment_type": "cash", "items": [{ "product_id": product_id, "quantity": quantity }] })
}

pub fn credit_sale(customer_id: &str, product_id: &str, quantity: i64) -> Value {
    json!({
        "payment_type": "credit",
        "customer_id": customer_id,
        "items": [{ "product_id": product_id, "quantity": quantity }]
    })
}

pub async fn sell(client: &Client, token: &str, body: &Value) -> (Status, Value) {
    send_json(client, Method::Post, PATH, token, body).await
}

pub async fn sold(client: &Client, token: &str, body: &Value) -> Value {
    let (status, invoice) = sell(client, token, body).await;
    assert_eq!(status, Status::Created, "{invoice}");
    invoice
}

pub async fn get(client: &Client, token: &str, id: &str) -> (Status, Value) {
    send(client, Method::Get, &format!("{PATH}/{id}"), token).await
}

pub async fn search(client: &Client, token: &str, query: &str) -> (Status, Value) {
    send(client, Method::Get, &format!("{PATH}?{query}"), token).await
}

pub async fn stock(client: &Client, token: &str, product_id: &str) -> i64 {
    let path = format!("/api/v1/products/{product_id}");
    send(client, Method::Get, &path, token).await.1["stock"]
        .as_i64()
        .expect("stock")
}

pub async fn invoice_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM invoices")
        .fetch_one(pool)
        .await
        .expect("conteo")
}

pub async fn event_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM business_events")
        .fetch_one(pool)
        .await
        .expect("eventos")
}

pub async fn set_created_at(pool: &PgPool, id: &str, created_at: &str) {
    sqlx::query("UPDATE invoices SET created_at = $2::TIMESTAMPTZ WHERE id = $1::UUID")
        .bind(id)
        .bind(created_at)
        .execute(pool)
        .await
        .expect("fecha");
}

pub fn id_of(value: &Value) -> String {
    value["id"].as_str().expect("id").to_owned()
}

/// Comprueba solo los campos indicados.
pub fn assert_fields(actual: &Value, expected: Value) {
    for (field, value) in expected.as_object().expect("objeto") {
        assert_eq!(&actual[field], value, "{field}: {actual}");
    }
}
