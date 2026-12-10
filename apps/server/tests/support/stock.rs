use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::{send, send_json};
use super::products::path_of;

pub async fn patch(client: &Client, token: &str, product: &Value, body: Value) -> (Status, Value) {
    let path = format!("{}/stock", path_of(product));
    send_json(client, Method::Patch, &path, token, &body).await
}

pub async fn history(client: &Client, token: &str, product: &Value) -> (Status, Value) {
    let path = format!("{}/stock-movements", path_of(product));
    send(client, Method::Get, &path, token).await
}

pub async fn feed(client: &Client, token: &str, query: &str) -> (Status, Value) {
    send(client, Method::Get, &format!("/api/v1/stock-movements?{query}"), token).await
}

pub async fn product_with_stock(client: &Client, token: &str, name: &str, stock: i32) -> Value {
    let body = json!({ "name": name, "price_usd": 1, "stock": stock });
    super::products::created(client, token, body).await
}

pub async fn stock_of(pool: &PgPool, product: &Value) -> i32 {
    let id: uuid::Uuid = product["id"].as_str().expect("id").parse().expect("uuid");
    sqlx::query_scalar("SELECT stock FROM products WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("stock")
}

/// Movimientos sin evento `stock.moved` con el mismo `stock_after`, más eventos sin movimiento.
pub async fn unmatched_movements(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM stock_movements m
         FULL JOIN (SELECT * FROM business_events WHERE type = 'stock.moved') e
           ON e.business_id = m.business_id AND (e.payload->>'movement_id')::UUID = m.id
              AND (e.payload->>'stock_after')::INTEGER = m.stock_after
         WHERE m.id IS NULL OR e.seq IS NULL",
    )
    .fetch_one(pool)
    .await
    .expect("conteo")
}
