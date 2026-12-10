#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Method;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{send, send_json};
use support::customers::{PATH, created, juan, setup, with};

#[sqlx::test]
async fn customers_eventos_de_alta_cambio_y_baja(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let customer = created(&client, &token, juan()).await;
    let path = format!("{PATH}/{}", customer["id"].as_str().expect("id"));
    send_json(&client, Method::Put, &path, &token, &juan()).await;
    send_json(
        &client,
        Method::Put,
        &path,
        &token,
        &with(juan(), json!({ "last_name": "Pérez Gil" })),
    )
    .await;
    send(&client, Method::Delete, &path, &token).await;
    let payloads: Vec<Value> =
        sqlx::query_scalar("SELECT payload FROM business_events WHERE type = 'customer.changed' ORDER BY seq")
            .fetch_all(&pool)
            .await
            .expect("eventos");
    let actions: Vec<Value> = payloads.iter().map(|payload| payload["action"].clone()).collect();
    assert_eq!(actions, [json!("created"), json!("updated"), json!("deleted")]);
    assert!(payloads.iter().all(|payload| payload["id"] == customer["id"]));
}
