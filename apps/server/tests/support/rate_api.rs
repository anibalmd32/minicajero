use std::sync::Arc;

use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::{send, send_json};
use super::rates::{FakeRates, client_with_rates};

pub async fn setup(pool: &PgPool) -> (Client, String, Arc<FakeRates>) {
    let rates = FakeRates::offline();
    let client = client_with_rates(pool, rates.clone()).await;
    let (token, _) = super::auth::activated_business(&client, pool, "a@b.co").await;
    (client, token, rates)
}

pub async fn manual(client: &Client, token: &str, rate: Value) -> (Status, Value) {
    send_json(
        client,
        Method::Put,
        "/api/v1/exchange-rate/manual",
        token,
        &json!({ "rate": rate }),
    )
    .await
}

pub async fn mode(client: &Client, token: &str, mode: &str) -> (Status, Value) {
    send_json(
        client,
        Method::Put,
        "/api/v1/exchange-rate/mode",
        token,
        &json!({ "mode": mode }),
    )
    .await
}

pub async fn refresh(client: &Client, token: &str) -> (Status, Value) {
    send(client, Method::Post, "/api/v1/exchange-rate/refresh", token).await
}

pub async fn current(client: &Client, token: &str) -> Value {
    send(client, Method::Get, "/api/v1/exchange-rate", token).await.1
}
