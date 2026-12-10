#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use rocket::tokio;
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body, send};

async fn client(pool: &PgPool) -> rocket::local::asynchronous::Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

async fn active_devices(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM devices WHERE revoked_at IS NULL")
        .fetch_one(pool)
        .await
        .expect("conteo")
}

#[sqlx::test]
async fn auth_el_sexto_dispositivo_responde_409_y_tras_revocar_uno_entra(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let body = login_body("ana@b.co", PASSWORD, "windows");
    let mut tokens = Vec::new();
    for _ in 0..4 {
        let (status, created) = login(&client, &body).await;
        assert_eq!(status, Status::Created);
        tokens.push(created["token"].as_str().expect("token").to_owned());
    }
    let (status, rejected) = login(&client, &body).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        rejected["error"],
        "Ya hay 5 dispositivos vinculados. Revoca uno para vincular otro"
    );
    send(&client, Method::Post, "/api/v1/auth/logout", &tokens[0]).await;
    assert_eq!(login(&client, &body).await.0, Status::Created);
}

#[sqlx::test]
async fn auth_cinco_logins_simultaneos_con_cupo_para_uno_crean_un_solo_dispositivo(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let body = login_body("ana@b.co", PASSWORD, "windows");
    for _ in 0..3 {
        assert_eq!(login(&client, &body).await.0, Status::Created);
    }
    let (a, b, c, d, e) = tokio::join!(
        login(&client, &body),
        login(&client, &body),
        login(&client, &body),
        login(&client, &body),
        login(&client, &body)
    );
    let results = [a, b, c, d, e];
    let created = results.iter().filter(|(status, _)| *status == Status::Created).count();
    let rejected = results.iter().filter(|(status, _)| *status == Status::Conflict).count();
    assert_eq!((created, rejected), (1, 4));
    assert_eq!(active_devices(&pool).await, 5);
}

#[sqlx::test]
async fn auth_un_dispositivo_sin_uso_en_90_dias_vence_y_la_limpieza_lo_revoca(pool: PgPool) {
    let client = client(&pool).await;
    let (token, _) = activated_business(&client, &pool, "ana@b.co").await;
    sqlx::query("UPDATE devices SET last_seen_at = now() - interval '91 days'")
        .execute(&pool)
        .await
        .expect("envejecer");
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", &token).await.0,
        Status::Unauthorized
    );
    let report = minicajero_server::services::maintenance::run_cleanup(&pool)
        .await
        .expect("limpieza");
    assert_eq!(report.revoked_devices, 1);
    assert_eq!(active_devices(&pool).await, 0);
}

#[sqlx::test]
async fn auth_el_uso_renueva_el_vencimiento(pool: PgPool) {
    let client = client(&pool).await;
    let (token, _) = activated_business(&client, &pool, "ana@b.co").await;
    sqlx::query("UPDATE devices SET last_seen_at = now() - interval '89 days'")
        .execute(&pool)
        .await
        .expect("envejecer");
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", &token).await.0,
        Status::Ok
    );
    let fresh: bool = sqlx::query_scalar("SELECT last_seen_at > now() - interval '1 minute' FROM devices")
        .fetch_one(&pool)
        .await
        .expect("fecha");
    assert!(fresh);
}

async fn link_with_new_code(client: &rocket::local::asynchronous::Client, owner: &str) -> Status {
    let (_, code) = send(client, Method::Post, "/api/v1/devices/link-codes", owner).await;
    let body = serde_json::json!({ "code": code["code"], "device_name": "Teléfono", "platform": "android" });
    let request = client.post("/api/v1/auth/link").header(rocket::http::ContentType::JSON);
    request.body(body.to_string()).dispatch().await.status()
}

#[sqlx::test]
async fn auth_el_evento_de_alta_dice_como_se_unio_el_dispositivo(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let body = login_body("ana@b.co", PASSWORD, "web");
    assert_eq!(login(&client, &body).await.0, Status::Created);
    assert_eq!(link_with_new_code(&client, &owner).await, Status::Created);
    let query = "SELECT payload->>'origin' FROM business_events WHERE type = 'device.linked' ORDER BY seq";
    let origins: Vec<String> = sqlx::query_scalar(query).fetch_all(&pool).await.expect("eventos");
    assert_eq!(origins, ["activation", "login", "link"]);
}
