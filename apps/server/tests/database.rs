#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::db::{self, MIGRATOR};
use minicajero_server::errors::ApiError;
use minicajero_server::repositories::app_meta;
use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::migrate::MigrateError;

async fn stored_value(pool: &PgPool, key: &str) -> Option<String> {
    let mut tx = db::begin(pool).await.expect("transacción");
    app_meta::find_value(&mut tx, key).await.expect("consulta")
}

async fn save_then(pool: &PgPool, key: &str, fail: bool) -> Result<(), ApiError> {
    let mut tx = db::begin(pool).await?;
    app_meta::save_value(&mut tx, key, "valor").await?;
    if fail {
        return Err(ApiError::Conflict {
            message: "El servicio falló después de escribir".into(),
            details: None,
        });
    }
    db::commit(tx).await
}

#[sqlx::test]
async fn health_responde_ok_con_la_base(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool)).await;
    let response = client.get("/api/v1/health").dispatch().await;
    assert_eq!(response.status(), Status::Ok);
    let body = response.into_json::<Value>().await.expect("cuerpo JSON");
    assert_eq!(
        body,
        json!({ "app": "minicajero", "version": env!("CARGO_PKG_VERSION"), "status": "ok", "env": "test" })
    );
}

#[sqlx::test]
async fn las_migraciones_crean_app_meta(pool: PgPool) {
    assert!(stored_value(&pool, "schema_created_at").await.is_some());
}

#[sqlx::test]
async fn la_transaccion_se_confirma_si_el_servicio_termina_bien(pool: PgPool) {
    save_then(&pool, "prueba", false).await.expect("servicio correcto");
    assert_eq!(stored_value(&pool, "prueba").await.as_deref(), Some("valor"));
}

#[sqlx::test]
async fn la_transaccion_se_revierte_si_el_servicio_falla(pool: PgPool) {
    let result = save_then(&pool, "prueba", true).await;
    assert!(matches!(result, Err(ApiError::Conflict { .. })));
    assert_eq!(stored_value(&pool, "prueba").await, None);
}

#[sqlx::test]
async fn falla_si_la_base_es_mas_nueva_que_la_app(pool: PgPool) {
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (99991231000000, 'futura', true, '\\x00', 0)",
    )
    .execute(&pool)
    .await
    .expect("migración simulada");
    let result = MIGRATOR.run(&pool).await;
    assert!(matches!(result, Err(MigrateError::VersionMissing(99991231000000))));
}
