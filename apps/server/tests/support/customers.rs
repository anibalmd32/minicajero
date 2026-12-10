use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::{send, send_json};

pub const PATH: &str = "/api/v1/customers";

pub fn juan() -> Value {
    json!({ "first_name": "  Juan   Carlos ", "last_name": "Pérez", "doc_type": "V", "doc_number": "12.345.678" })
}

pub fn with(base: Value, changes: Value) -> Value {
    let mut merged = base;
    for (field, value) in changes.as_object().expect("objeto") {
        merged[field] = value.clone();
    }
    merged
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
    let (status, customer) = create(client, token, body).await;
    assert_eq!(status, Status::Created, "{customer}");
    customer
}

pub async fn person(client: &Client, token: &str, first: &str, last: &str, doc: &str) -> Value {
    let body = json!({ "first_name": first, "last_name": last, "doc_type": "V", "doc_number": doc });
    created(client, token, body).await
}

pub async fn search(client: &Client, token: &str, query: &str) -> (Status, Value) {
    send(client, Method::Get, &format!("{PATH}?{query}"), token).await
}

pub async fn field_of(client: &Client, token: &str, q: &str, field: &str) -> Vec<String> {
    let query = format!("q={}", urlencode(q));
    let (_, page) = search(client, token, &query).await;
    let items = page["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| item[field].as_str().unwrap_or_default().to_owned())
        .collect()
}

pub fn urlencode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// Reemplaza una función SQL de saldo o facturas (las completan T-025 y T-027) para probar sus efectos.
pub async fn fake_function(pool: &PgPool, name: &str, body: &str) {
    let sql = format!(
        "CREATE OR REPLACE FUNCTION {name}(p_business_id UUID, p_customer_id UUID) RETURNS BIGINT
         LANGUAGE sql STABLE AS $$ {body} $$"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("función");
}
