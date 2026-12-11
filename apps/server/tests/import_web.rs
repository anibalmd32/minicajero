#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::build;
use minicajero_server::config::AppConfig;
use rocket::http::{ContentType, Header, Status};
use rocket::local::asynchronous::Client;
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body};

const APP_ORIGIN: &str = "https://app.minicajero.test";
const BOUNDARY: &str = "limite-de-prueba";
const NOT_JSON: &str = "El cuerpo debe enviarse como application/json";

async fn web_client(pool: &PgPool) -> Client {
    let config = AppConfig {
        allowed_origins: vec![APP_ORIGIN.to_owned()],
        ..support::test_config()
    };
    let client = support::client_with(build(config, pool.clone())).await;
    activated_business(&client, pool, "ana@b.co").await;
    let (status, _) = login(&client, &login_body("ana@b.co", PASSWORD, "web")).await;
    assert_eq!(status, Status::Created);
    client
}

fn multipart_body() -> String {
    format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"respaldo.db\"\r\n\
         Content-Type: application/octet-stream\r\n\r\nno es una base\r\n--{BOUNDARY}--\r\n"
    )
}

async fn post_multipart(client: &Client, path: &str, origin: &str) -> (Status, serde_json::Value) {
    let content_type = ContentType::new("multipart", "form-data").with_params(("boundary", BOUNDARY));
    let response = client
        .post(path)
        .header(Header::new("Origin", origin.to_owned()))
        .header(Header::new("Idempotency-Key", "8d0f3c5e-7a51-4bb0-9d1e-2f1c4a6b9e01"))
        .header(content_type)
        .body(multipart_body())
        .dispatch()
        .await;
    let status = response.status();
    (status, response.into_json().await.unwrap_or_default())
}

#[sqlx::test]
async fn import_con_cookie_admite_multipart_solo_en_su_ruta(pool: PgPool) {
    let client = web_client(&pool).await;
    let (_, import) = post_multipart(&client, "/api/v1/import/legacy", APP_ORIGIN).await;
    assert_ne!(import["error"], NOT_JSON);
    let (status, other) = post_multipart(&client, "/api/v1/customers", APP_ORIGIN).await;
    assert_eq!((status, other["error"].as_str()), (Status::BadRequest, Some(NOT_JSON)));
}

#[sqlx::test]
async fn import_con_cookie_y_origin_ajeno_responde_403(pool: PgPool) {
    let client = web_client(&pool).await;
    let (status, body) = post_multipart(&client, "/api/v1/import/legacy", "https://malicioso.test").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (Status::Forbidden, Some("Origen no permitido"))
    );
}
