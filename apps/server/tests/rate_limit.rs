#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{ContentType, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{PASSWORD, activate, activated_business, activation_body, login, login_body};

async fn client(pool: &PgPool) -> Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

#[sqlx::test]
async fn rate_limit_seis_logins_fallidos_seguidos_devuelven_429(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let wrong = login_body("ana@b.co", "clave-mala", "web");
    for _ in 0..5 {
        assert_eq!(login(&client, &wrong).await.0, Status::Unauthorized);
    }
    let response = client
        .post("/api/v1/auth/login")
        .header(ContentType::JSON)
        .body(login_body("ana@b.co", PASSWORD, "web").to_string())
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::TooManyRequests);
    assert!(response.headers().get_one("Retry-After").is_some());
    let body: Value = response.into_json().await.expect("json");
    assert_eq!(body["error"], "Demasiados intentos. Inténtalo de nuevo en unos minutos");
}

#[sqlx::test]
async fn rate_limit_un_login_correcto_limpia_los_fallos_de_la_cuenta(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let wrong = login_body("ana@b.co", "clave-mala", "web");
    for _ in 0..4 {
        login(&client, &wrong).await;
    }
    assert_eq!(
        login(&client, &login_body("ana@b.co", PASSWORD, "web")).await.0,
        Status::Created
    );
    for _ in 0..4 {
        assert_eq!(login(&client, &wrong).await.0, Status::Unauthorized);
    }
}

#[sqlx::test]
async fn rate_limit_diez_claves_falsas_bloquean_la_activacion_desde_esa_ip(pool: PgPool) {
    let client = client(&pool).await;
    for _ in 0..10 {
        let body = activation_body("MC-00000-00000-00000-00000", "a@b.co");
        assert_eq!(activate(&client, &body).await.0, Status::Conflict);
    }
    let key = support::auth::new_key(&pool).await;
    assert_eq!(
        activate(&client, &activation_body(&key, "a@b.co")).await.0,
        Status::TooManyRequests
    );
}

#[sqlx::test]
async fn rate_limit_un_cuerpo_de_mas_de_1_mib_responde_400(pool: PgPool) {
    let client = client(&pool).await;
    let big = json!({ "email": "a".repeat(1_100_000) }).to_string();
    let response = client
        .post("/api/v1/auth/login")
        .header(ContentType::JSON)
        .body(big)
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::BadRequest);
    let body: Value = response.into_json().await.expect("json");
    assert_eq!(body["error"], "El cuerpo de la solicitud es demasiado grande");
}

#[sqlx::test]
async fn rate_limit_las_respuestas_de_la_api_llevan_cabeceras_de_seguridad(pool: PgPool) {
    let client = client(&pool).await;
    let response = client.get("/api/v1/health").dispatch().await;
    let headers = response.headers();
    assert_eq!(
        headers.get_one("Strict-Transport-Security"),
        Some("max-age=31536000; includeSubDomains")
    );
    assert_eq!(headers.get_one("X-Content-Type-Options"), Some("nosniff"));
    assert_eq!(headers.get_one("Referrer-Policy"), Some("no-referrer"));
    assert_eq!(headers.get_one("Cache-Control"), Some("no-store"));
}
