#![allow(clippy::expect_used, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::events::EventBus;
use minicajero_server::services::exchange_rates::current_rate;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::rate_sync::{api_rows, setup, view};
use support::rates::API_DATE;

#[sqlx::test]
async fn exchange_rates_sin_tasa_el_resumen_es_nulo_y_no_hay_tasa_vigente(pool: PgPool) {
    let (scope, _, syncer) = setup(&pool).await;
    let overview = view(&pool, &syncer, &scope).await;
    assert_eq!(overview["rate"], Value::Null);
    assert_eq!(
        (overview["source"].clone(), overview["mode"].clone()),
        (Value::Null, json!("auto"))
    );
    assert_eq!(overview["status"]["online"], false);
    assert_eq!(overview["status"]["stale"], true);
    let mut conn = pool.acquire().await.expect("conexión");
    assert_eq!(current_rate(&mut conn, &scope).await.expect("tasa"), None);
}

#[sqlx::test]
async fn exchange_rates_registra_la_tasa_oficial_y_marca_en_linea(pool: PgPool) {
    let (scope, rates, syncer) = setup(&pool).await;
    rates.answer("888.8909", "2026-10-29T00:00:00-04:00");
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    let overview = view(&pool, &syncer, &scope).await;
    assert_eq!(overview["rate"], json!(888.8909));
    assert_eq!(overview["source"], "api");
    assert_eq!(overview["api_date"], "2026-10-29T04:00:00Z");
    assert_eq!(
        (
            overview["status"]["online"].clone(),
            overview["status"]["stale"].clone()
        ),
        (json!(true), json!(false))
    );
    let mut conn = pool.acquire().await.expect("conexión");
    let current = current_rate(&mut conn, &scope).await.expect("tasa").expect("vigente");
    assert_eq!(current.rate.to_string(), "888.8909");
}

#[sqlx::test]
async fn exchange_rates_no_duplica_si_valor_y_fecha_no_cambian(pool: PgPool) {
    let (_, rates, syncer) = setup(&pool).await;
    rates.answer("36.5", API_DATE);
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    let first = api_rows(&pool).await;
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    let second = api_rows(&pool).await;
    assert_eq!(second.len(), 1);
    assert!(second[0].1 > first[0].1);
    rates.answer("36.6", API_DATE);
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    rates.answer("36.6", "2026-10-30T04:00:00.000Z");
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    let rows = api_rows(&pool).await;
    assert_eq!(
        rows.iter().map(|row| row.0).collect::<Vec<_>>(),
        [365_000, 366_000, 366_000]
    );
}

#[sqlx::test]
async fn exchange_rates_un_fallo_guarda_el_error_y_conserva_la_tasa(pool: PgPool) {
    let (scope, rates, syncer) = setup(&pool).await;
    rates.answer("40", API_DATE);
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    rates.fail();
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    let overview = view(&pool, &syncer, &scope).await;
    assert_eq!(overview["rate"], 40);
    assert_eq!(overview["status"]["online"], false);
    assert!(
        overview["status"]["last_error"]
            .as_str()
            .expect("error")
            .contains("Sin conexión")
    );
    assert_ne!(
        overview["status"]["last_attempt_at"],
        overview["status"]["last_success_at"]
    );
    rates.answer("40", API_DATE);
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    let status = view(&pool, &syncer, &scope).await["status"].clone();
    assert_eq!(
        (status["online"].clone(), status["last_error"].clone()),
        (json!(true), Value::Null)
    );
}

#[sqlx::test]
async fn exchange_rates_sincronizaciones_simultaneas_comparten_una_consulta(pool: PgPool) {
    let (scope, rates, syncer) = setup(&pool).await;
    rates.answer("50", API_DATE);
    rates.slow(Duration::from_millis(100));
    let bus = EventBus::default();
    let (first, second) = rocket::tokio::join!(syncer.sync(&pool, &bus), syncer.sync(&pool, &bus));
    first.expect("primera");
    second.expect("segunda");
    assert_eq!(rates.calls(), 1);
    let overview = view(&pool, &syncer, &scope).await;
    assert_eq!(
        (overview["rate"].clone(), overview["status"]["syncing"].clone()),
        (json!(50), json!(false))
    );
}
