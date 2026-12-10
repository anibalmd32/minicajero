#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{ContentType, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::bearer;
use support::invoices::{cash_sale, get, product, set_rate, setup, sold};

async fn void_with_raw_body(client: &Client, token: &str, id: &str, body: &str) -> (Status, Value) {
    let response = client
        .post(format!("/api/v1/invoices/{id}/void"))
        .header(bearer(token))
        .header(ContentType::JSON)
        .body(body)
        .dispatch()
        .await;
    let status = response.status();
    (status, response.into_json().await.unwrap_or(Value::Null))
}

#[sqlx::test]
async fn hardening_anular_con_un_cuerpo_que_no_es_json_responde_400_y_no_anula(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(36.5)).await;
    let item = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token, &cash_sale(&item, 2)).await;
    let id = invoice["id"].as_str().expect("id");
    let (status, error) = void_with_raw_body(&client, &token, id, "{\"reason\": \"Cliente devolvió").await;
    assert_eq!(status, Status::BadRequest, "{error}");
    assert_eq!(error["error"], "El cuerpo no es JSON válido");
    assert_eq!(get(&client, &token, id).await.1["status"], "paid");
    let (status, voided) = void_with_raw_body(&client, &token, id, "").await;
    assert_eq!(status, Status::Ok, "{voided}");
    assert_eq!(voided["status"], "void");
}
