#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{ContentType, Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::auth::send;
use support::invoices::setup;
use support::legacy::{backup, import};

async fn no_data(pool: &PgPool) {
    let rows: i64 = sqlx::query_scalar("SELECT (SELECT count(*) FROM customers) + (SELECT count(*) FROM invoices)")
        .fetch_one(pool)
        .await
        .expect("conteo");
    assert_eq!(rows, 0);
}

#[sqlx::test]
async fn import_un_archivo_que_no_es_sqlite_danado_o_de_otra_version_responde_400(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (status, error) = import(&client, &token, b"esto no es una base de datos", None).await;
    assert_eq!(status, Status::BadRequest);
    assert!(error["error"].as_str().expect("mensaje").contains("SQLite"));
    let mut damaged = backup(true, "");
    let middle = damaged.len() / 2;
    damaged[middle..middle + 4096].fill(0xAB);
    assert_eq!(import(&client, &token, &damaged, None).await.0, Status::BadRequest);
    let older = backup(true, "DELETE FROM schema_migrations WHERE version = 7");
    let (status, error) = import(&client, &token, &older, None).await;
    assert_eq!(status, Status::BadRequest);
    assert!(error["error"].as_str().expect("mensaje").contains("otra versión"));
    no_data(&pool).await;
}

#[sqlx::test]
async fn import_solo_el_dueno_y_un_reintento_devuelve_el_mismo_resumen(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (_, code) = send(&client, Method::Post, "/api/v1/devices/link-codes", &token).await;
    let body = json!({ "code": code["code"], "device_name": "Caja 2", "platform": "android" });
    let response = client
        .post("/api/v1/auth/link")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .await;
    let linked: serde_json::Value = response.into_json().await.expect("vínculo");
    let cashier = linked["token"].as_str().expect("token");
    assert_eq!(
        import(&client, cashier, &backup(true, ""), None).await.0,
        Status::Forbidden
    );
    no_data(&pool).await;
    let key = support::keyed::new_key();
    let file = backup(true, "");
    let first = import(&client, &token, &file, Some(&key)).await;
    let again = import(&client, &token, &file, Some(&key)).await;
    assert_eq!(
        (first.0, again.0, first.1.clone()),
        (Status::Created, Status::Created, again.1)
    );
}

#[sqlx::test]
async fn import_un_dato_que_no_cumple_las_reglas_no_deja_nada(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let broken = backup(true, "UPDATE customers SET doc_number = '12' WHERE id = 2");
    let (status, error) = import(&client, &token, &broken, None).await;
    assert_eq!(status, Status::BadRequest, "{error}");
    no_data(&pool).await;
}
