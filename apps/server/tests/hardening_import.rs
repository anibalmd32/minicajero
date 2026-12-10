#![allow(clippy::expect_used, dead_code)]

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use rocket::http::{ContentType, Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{activated_business, send};
use support::legacy::{backup, import};

const RECURSIVE_VIEW: &str = "DROP TABLE stock_movements;
    CREATE VIEW stock_movements AS WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c)
    SELECT x AS id, 1 AS product_id, 1 AS delta, 1 AS stock_after, 'x' AS reason,
           '2026-01-01T00:00:00.000Z' AS created_at FROM c";
const MANY_SETTINGS: &str = "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 1100)
    INSERT INTO settings (key, value) SELECT 'clave' || x, 'valor' FROM c";

fn upload_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mc-subidas-{}", uuid::Uuid::now_v7()));
    std::fs::create_dir_all(&dir).expect("carpeta de subidas");
    dir
}

fn files_in(dir: &Path) -> usize {
    std::fs::read_dir(dir).expect("carpeta de subidas").count()
}

async fn client_with_uploads_in(pool: &PgPool, dir: &Path) -> Client {
    let rocket = support::test_rocket(pool.clone());
    let figment = rocket
        .figment()
        .clone()
        .merge(("temp_dir", dir.to_string_lossy().into_owned()));
    support::client_with(rocket.configure(figment)).await
}

async fn linked_device(client: &Client, owner: &str) -> String {
    let (_, code) = send(client, Method::Post, "/api/v1/devices/link-codes", owner).await;
    let body = json!({ "code": code["code"], "device_name": "Caja 2", "platform": "android" });
    let response = client
        .post("/api/v1/auth/link")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .await;
    let linked: Value = response.into_json().await.expect("vínculo");
    linked["token"].as_str().expect("token").to_owned()
}

async fn rejected(client: &Client, token: &str, extra: &str) -> String {
    let bytes = backup(true, extra);
    let attempt = import(client, token, &bytes, None);
    let (status, error) = rocket::tokio::time::timeout(Duration::from_secs(20), attempt)
        .await
        .expect("la importación debe responder sin colgarse");
    assert_eq!(status, Status::BadRequest, "{extra}: {error}");
    error["error"].as_str().expect("mensaje").to_owned()
}

#[sqlx::test]
async fn hardening_ninguna_subida_deja_archivos_en_el_disco(pool: PgPool) {
    let dir = upload_dir();
    let client = client_with_uploads_in(&pool, &dir).await;
    let (owner, _) = activated_business(&client, &pool, "a@b.co").await;
    let phone = linked_device(&client, &owner).await;
    let valid = backup(true, "");
    assert_eq!(import(&client, &phone, &valid, None).await.0, Status::Forbidden);
    assert_eq!(files_in(&dir), 0, "tras el 403 del dispositivo vinculado");
    let (status, _) = import(&client, &owner, b"esto no es una base de datos", None).await;
    assert_eq!(status, Status::BadRequest);
    assert_eq!(files_in(&dir), 0, "tras un archivo que no es SQLite");
    assert_eq!(import(&client, &owner, &valid, None).await.0, Status::Created);
    assert_eq!(files_in(&dir), 0, "tras una importación correcta");
    assert_eq!(import(&client, &owner, &valid, None).await.0, Status::Conflict);
    assert_eq!(files_in(&dir), 0, "tras un 409 por negocio con datos");
    std::fs::remove_dir_all(&dir).expect("limpieza");
}

#[sqlx::test]
async fn hardening_un_respaldo_con_vistas_disparadores_o_tablas_ajenas_se_rechaza_sin_colgarse(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (owner, _) = activated_business(&client, &pool, "a@b.co").await;
    assert!(rejected(&client, &owner, RECURSIVE_VIEW).await.contains("vistas"));
    assert!(
        rejected(&client, &owner, "CREATE VIEW espia AS SELECT 1")
            .await
            .contains("vistas")
    );
    let trigger = "CREATE TRIGGER espia AFTER INSERT ON customers BEGIN SELECT 1; END";
    assert!(rejected(&client, &owner, trigger).await.contains("disparadores"));
    assert!(
        rejected(&client, &owner, "DROP TABLE payments")
            .await
            .contains("tablas")
    );
    let rows: i64 = sqlx::query_scalar("SELECT (SELECT count(*) FROM customers) + (SELECT count(*) FROM products)")
        .fetch_one(&pool)
        .await
        .expect("conteo");
    assert_eq!(rows, 0);
}

#[sqlx::test]
async fn hardening_un_respaldo_con_demasiadas_filas_o_valores_enormes_responde_400(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (owner, _) = activated_business(&client, &pool, "a@b.co").await;
    assert!(rejected(&client, &owner, MANY_SETTINGS).await.contains("máximo"));
    let huge = "UPDATE customers SET first_name = substr(hex(zeroblob(10000)), 1, 20000)";
    rejected(&client, &owner, huge).await;
    let with_nul = "UPDATE customers SET first_name = 'Ana' || char(0) || 'x'";
    assert!(
        rejected(&client, &owner, with_nul)
            .await
            .contains("no cumplen las reglas")
    );
}
