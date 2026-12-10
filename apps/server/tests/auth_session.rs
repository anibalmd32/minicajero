#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body, send, send_json};

async fn client(pool: &PgPool) -> rocket::local::asynchronous::Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

#[sqlx::test]
async fn auth_sin_token_responde_401_en_json(pool: PgPool) {
    let client = client(&pool).await;
    let response = client.get("/api/v1/auth/session").dispatch().await;
    assert_eq!(response.status(), Status::Unauthorized);
    let body: serde_json::Value = response.into_json().await.expect("json");
    assert_eq!(body, json!({ "error": "Inicia sesión para continuar" }));
    let (status, _) = send(&client, Method::Get, "/api/v1/auth/session", "token-falso").await;
    assert_eq!(status, Status::Unauthorized);
}

#[sqlx::test]
async fn auth_login_crea_un_dispositivo_y_session_lo_devuelve(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let (status, body) = login(&client, &login_body("ANA@b.co", PASSWORD, "android")).await;
    assert_eq!(status, Status::Created);
    let token = body["token"].as_str().expect("token");
    let (status, session) = send(&client, Method::Get, "/api/v1/auth/session", token).await;
    assert_eq!(status, Status::Ok);
    assert_eq!(session["device"]["platform"], "android");
    assert_eq!(session["user"]["email"], "ana@b.co");
}

#[sqlx::test]
async fn auth_credenciales_incorrectas_responden_401_sin_distinguir(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let (status, wrong) = login(&client, &login_body("ana@b.co", "otra-clave", "web")).await;
    assert_eq!(status, Status::Unauthorized);
    let (status, missing) = login(&client, &login_body("nadie@b.co", PASSWORD, "web")).await;
    assert_eq!(status, Status::Unauthorized);
    assert_eq!(wrong, missing);
}

#[sqlx::test]
async fn auth_dispositivo_revocado_recibe_401(pool: PgPool) {
    let client = client(&pool).await;
    let (token, _) = activated_business(&client, &pool, "ana@b.co").await;
    let (status, _) = send(&client, Method::Post, "/api/v1/auth/logout", &token).await;
    assert_eq!(status, Status::NoContent);
    let (status, _) = send(&client, Method::Get, "/api/v1/auth/session", &token).await;
    assert_eq!(status, Status::Unauthorized);
}

#[sqlx::test]
async fn auth_cambiar_contrasena_revoca_los_logins(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let (_, phone) = login(&client, &login_body("ana@b.co", PASSWORD, "android")).await;
    let phone = phone["token"].as_str().expect("token");
    let change = json!({ "current": PASSWORD, "new": "nueva-clave-2" });
    let wrong = json!({ "current": "mala", "new": "nueva-clave-2" });
    let (status, body) = send_json(&client, Method::Post, "/api/v1/auth/password", &owner, &wrong).await;
    assert_eq!(
        (status, body["details"]["current"].is_string()),
        (Status::BadRequest, true)
    );
    let (status, _) = send_json(&client, Method::Post, "/api/v1/auth/password", &owner, &change).await;
    assert_eq!(status, Status::NoContent);
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", phone).await.0,
        Status::Unauthorized
    );
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", &owner).await.0,
        Status::Ok
    );
    let (status, _) = login(&client, &login_body("ana@b.co", "nueva-clave-2", "web")).await;
    assert_eq!(status, Status::Created);
}

#[sqlx::test]
async fn auth_aislamiento_b_no_ve_ni_cambia_la_sesion_de_a(pool: PgPool) {
    let client = client(&pool).await;
    let (token_a, _) = activated_business(&client, &pool, "a@b.co").await;
    let (_, login_a) = login(&client, &login_body("a@b.co", PASSWORD, "android")).await;
    let phone_a = login_a["token"].as_str().expect("token");
    let (token_b, body_b) = activated_business(&client, &pool, "b@b.co").await;
    let (_, session_b) = send(&client, Method::Get, "/api/v1/auth/session", &token_b).await;
    assert_eq!(session_b["business"]["id"], body_b["session"]["business"]["id"]);
    assert_eq!(session_b["user"]["email"], "b@b.co");
    let change = json!({ "current": PASSWORD, "new": "nueva-clave-2" });
    send_json(&client, Method::Post, "/api/v1/auth/password", &token_b, &change).await;
    send(&client, Method::Post, "/api/v1/auth/logout", &token_b).await;
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", phone_a).await.0,
        Status::Ok
    );
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", &token_a).await.0,
        Status::Ok
    );
    assert_eq!(
        login(&client, &login_body("a@b.co", PASSWORD, "web")).await.0,
        Status::Created
    );
}
