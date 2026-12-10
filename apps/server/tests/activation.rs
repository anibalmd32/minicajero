#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use rocket::tokio;
use serde_json::Value;
use sqlx::PgPool;
use support::auth::{activate, activation_body, new_key};

async fn client(pool: &PgPool) -> rocket::local::asynchronous::Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .expect("conteo")
}

#[sqlx::test]
async fn activation_crea_negocio_dueno_y_dispositivo(pool: PgPool) {
    let client = client(&pool).await;
    let key = new_key(&pool).await;
    let (status, body) = activate(&client, &activation_body(&key, "Ana@Correo.com")).await;
    assert_eq!(status, Status::Created);
    assert_eq!(body["token"].as_str().map(str::len), Some(43));
    assert_eq!(body["session"]["business"]["name"], "Bodega La Esquina");
    assert_eq!(body["session"]["user"]["email"], "ana@correo.com");
    assert_eq!(body["session"]["user"]["role"], "owner");
    assert_eq!(body["session"]["device"]["platform"], "windows");
    assert_eq!(count(&pool, "business_counters").await, 1);
}

#[sqlx::test]
async fn activation_la_clave_se_canjea_una_sola_vez(pool: PgPool) {
    let client = client(&pool).await;
    let key = new_key(&pool).await;
    assert_eq!(
        activate(&client, &activation_body(&key, "a@b.co")).await.0,
        Status::Created
    );
    let (status, body) = activate(&client, &activation_body(&key, "otro@b.co")).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(body["error"], "La clave de activación no es válida o ya se usó");
}

#[sqlx::test]
async fn activation_dos_canjes_simultaneos_crean_un_solo_negocio(pool: PgPool) {
    let client = client(&pool).await;
    let key = new_key(&pool).await;
    let (one, two) = (activation_body(&key, "uno@b.co"), activation_body(&key, "dos@b.co"));
    let (first, second) = tokio::join!(activate(&client, &one), activate(&client, &two));
    let mut statuses = [first.0.code, second.0.code];
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 409]);
    assert_eq!(count(&pool, "businesses").await, 1);
}

#[sqlx::test]
async fn activation_correo_registrado_responde_409_con_detalle(pool: PgPool) {
    let client = client(&pool).await;
    let first = new_key(&pool).await;
    assert_eq!(
        activate(&client, &activation_body(&first, "ana@b.co")).await.0,
        Status::Created
    );
    let second = new_key(&pool).await;
    let (status, body) = activate(&client, &activation_body(&second, "ANA@b.co")).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(body["details"]["email"], "Ya hay una cuenta con este correo");
    let (status, _) = activate(&client, &activation_body(&second, "nueva@b.co")).await;
    assert_eq!(status, Status::Created, "la clave sigue disponible tras el 409");
}

#[sqlx::test]
async fn activation_la_clave_y_el_token_no_se_guardan_en_texto_plano(pool: PgPool) {
    let client = client(&pool).await;
    let key = new_key(&pool).await;
    let (_, body) = activate(&client, &activation_body(&key, "a@b.co")).await;
    let token = body["token"].as_str().expect("token");
    let dump: Vec<String> = sqlx::query_scalar(
        "SELECT row_to_json(k)::TEXT FROM activation_keys k
         UNION ALL SELECT row_to_json(d)::TEXT FROM devices d
         UNION ALL SELECT row_to_json(u)::TEXT FROM users u",
    )
    .fetch_all(&pool)
    .await
    .expect("filas");
    let symbols = key.replace('-', "");
    for row in dump {
        assert!(!row.contains(&symbols[2..]) && !row.contains(token) && !row.contains(support::auth::PASSWORD));
    }
}

#[sqlx::test]
async fn activation_valida_los_campos(pool: PgPool) {
    let client = client(&pool).await;
    let mut body = activation_body("MC-123", "no-es-correo");
    body["password"] = Value::from("corta");
    body["platform"] = Value::from("ios");
    let (status, body) = activate(&client, &body).await;
    assert_eq!(status, Status::BadRequest);
    let details = body["details"].as_object().expect("detalles");
    let fields: Vec<&str> = details.keys().map(String::as_str).collect();
    assert_eq!(fields, ["email", "password", "platform"]);
}

#[sqlx::test]
async fn activation_clave_revocada_o_vencida_responde_409(pool: PgPool) {
    let client = client(&pool).await;
    let key = new_key(&pool).await;
    sqlx::query("UPDATE activation_keys SET expires_at = now() - interval '1 minute'")
        .execute(&pool)
        .await
        .expect("vencer");
    assert_eq!(
        activate(&client, &activation_body(&key, "a@b.co")).await.0,
        Status::Conflict
    );
    let malformed = activate(&client, &activation_body("MC-NO-ES-CLAVE", "a@b.co")).await;
    assert_eq!(malformed.0, Status::Conflict);
}
