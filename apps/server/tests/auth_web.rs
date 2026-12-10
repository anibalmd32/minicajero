#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::build;
use minicajero_server::config::AppConfig;
use rocket::http::{ContentType, Header, Method, Status};
use rocket::local::asynchronous::Client;
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body};

const APP_ORIGIN: &str = "https://app.minicajero.test";

async fn web_client(pool: &PgPool) -> Client {
    let config = AppConfig {
        allowed_origins: vec![APP_ORIGIN.to_owned(), "tauri://localhost".to_owned()],
        ..support::test_config()
    };
    support::client_with(build(config, pool.clone())).await
}

async fn web_login(client: &Client, pool: &PgPool) -> serde_json::Value {
    activated_business(client, pool, "ana@b.co").await;
    let (status, body) = login(client, &login_body("ana@b.co", PASSWORD, "web")).await;
    assert_eq!(status, Status::Created);
    body
}

#[sqlx::test]
async fn auth_en_la_web_el_token_va_en_una_cookie_httponly(pool: PgPool) {
    let client = web_client(&pool).await;
    let body = web_login(&client, &pool).await;
    assert!(body.get("token").is_none());
    let cookie = client.cookies().get("mc_sesion").expect("cookie").clone();
    assert_eq!(cookie.http_only(), Some(true));
    assert_eq!(cookie.secure(), Some(true));
    assert_eq!(cookie.same_site(), Some(rocket::http::SameSite::Strict));
    assert_eq!(cookie.path(), Some("/api"));
    let response = client.get("/api/v1/auth/session").dispatch().await;
    assert_eq!(response.status(), Status::Ok);
}

#[sqlx::test]
async fn auth_mutacion_con_cookie_y_origin_ajeno_responde_403(pool: PgPool) {
    let client = web_client(&pool).await;
    web_login(&client, &pool).await;
    let foreign = client
        .post("/api/v1/auth/logout")
        .header(Header::new("Origin", "https://malicioso.test"))
        .dispatch()
        .await;
    assert_eq!(foreign.status(), Status::Forbidden);
    let body: serde_json::Value = foreign.into_json().await.expect("json");
    assert_eq!(body["error"], "Origen no permitido");
    let missing = client.post("/api/v1/auth/logout").dispatch().await;
    assert_eq!(missing.status(), Status::Forbidden);
    let not_json = client
        .post("/api/v1/auth/password")
        .header(Header::new("Origin", APP_ORIGIN))
        .header(ContentType::Form)
        .body("current=x&new=y")
        .dispatch()
        .await;
    assert_eq!(not_json.status(), Status::BadRequest);
    let own = client
        .req(Method::Post, "/api/v1/auth/logout")
        .header(Header::new("Origin", APP_ORIGIN))
        .dispatch()
        .await;
    assert_eq!(own.status(), Status::NoContent);
}

#[sqlx::test]
async fn auth_cors_solo_para_origenes_permitidos(pool: PgPool) {
    let client = web_client(&pool).await;
    let preflight = client
        .req(Method::Options, "/api/v1/auth/login")
        .header(Header::new("Origin", "tauri://localhost"))
        .header(Header::new("Access-Control-Request-Method", "POST"))
        .dispatch()
        .await;
    assert_eq!(preflight.status(), Status::NoContent);
    let headers = preflight.headers();
    assert_eq!(
        headers.get_one("Access-Control-Allow-Origin"),
        Some("tauri://localhost")
    );
    assert_eq!(headers.get_one("Access-Control-Allow-Credentials"), Some("true"));
    let foreign = client
        .get("/api/v1/health")
        .header(Header::new("Origin", "https://malicioso.test"))
        .dispatch()
        .await;
    assert_eq!(foreign.headers().get_one("Access-Control-Allow-Origin"), None);
}
