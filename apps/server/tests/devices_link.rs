#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{ContentType, Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{activated_business, send};

async fn client(pool: &PgPool) -> Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

async fn new_code(client: &Client, token: &str) -> Value {
    let (status, body) = send(client, Method::Post, "/api/v1/devices/link-codes", token).await;
    assert_eq!(status, Status::Created, "{body}");
    body
}

async fn link(client: &Client, code: &str) -> (Status, Value) {
    let body = json!({ "code": code, "device_name": "Teléfono de Luis", "platform": "android" });
    let response = client
        .post("/api/v1/auth/link")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .await;
    let status = response.status();
    (status, response.into_json().await.unwrap_or(Value::Null))
}

#[sqlx::test]
async fn devices_un_codigo_se_canjea_una_sola_vez(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, activated) = activated_business(&client, &pool, "ana@b.co").await;
    let created = new_code(&client, &owner).await;
    let code = created["code"].as_str().expect("código");
    assert_eq!(code.len(), 8);
    assert_eq!(created["url"], format!("https://app.minicajero.test/vincular#c={code}"));
    let (status, linked) = link(&client, &code.to_lowercase()).await;
    assert_eq!(status, Status::Created);
    assert_eq!(linked["session"]["business"], activated["session"]["business"]);
    assert_eq!(linked["session"]["user"], Value::Null);
    let token = linked["token"].as_str().expect("token");
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", token).await.0,
        Status::Ok
    );
    let (status, again) = link(&client, code).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(again["error"], "El código no es válido o ya se usó");
}

#[sqlx::test]
async fn devices_un_codigo_vencido_responde_409_con_mensaje_claro(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let code = new_code(&client, &owner).await["code"]
        .as_str()
        .expect("código")
        .to_owned();
    sqlx::query("UPDATE link_codes SET expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .expect("vencer");
    let (status, body) = link(&client, &code).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        body["error"],
        "El código venció. Genera uno nuevo en el otro dispositivo"
    );
}

#[sqlx::test]
async fn devices_un_codigo_nuevo_anula_el_anterior(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let first = new_code(&client, &owner).await["code"]
        .as_str()
        .expect("código")
        .to_owned();
    let second = new_code(&client, &owner).await["code"]
        .as_str()
        .expect("código")
        .to_owned();
    assert_eq!(link(&client, &first).await.0, Status::Conflict);
    assert_eq!(link(&client, &second).await.0, Status::Created);
}

#[sqlx::test]
async fn devices_tras_5_fallos_la_ip_recibe_429(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let code = new_code(&client, &owner).await["code"]
        .as_str()
        .expect("código")
        .to_owned();
    for _ in 0..5 {
        assert_eq!(link(&client, "ZZZZZZZZ").await.0, Status::Conflict);
    }
    let response = client
        .post("/api/v1/auth/link")
        .header(ContentType::JSON)
        .body(json!({ "code": code, "device_name": "X", "platform": "web" }).to_string())
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::TooManyRequests);
    let retry_after: u64 = response
        .headers()
        .get_one("Retry-After")
        .expect("Retry-After")
        .parse()
        .expect("número");
    assert!((1..=600).contains(&retry_after));
}

#[sqlx::test]
async fn devices_el_vinculo_respeta_el_cupo_del_negocio(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    sqlx::query("UPDATE businesses SET max_devices = 1")
        .execute(&pool)
        .await
        .expect("cupo");
    let code = new_code(&client, &owner).await["code"]
        .as_str()
        .expect("código")
        .to_owned();
    let (status, body) = link(&client, &code).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        body["error"],
        "Ya hay 1 dispositivos vinculados. Revoca uno para vincular otro"
    );
}
