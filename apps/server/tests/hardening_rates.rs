#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::events::EventBus;
use minicajero_server::scope::BusinessScope;
use minicajero_server::services::exchange_rates::RateSyncer;
use serde_json::Value;
use sqlx::PgPool;
use support::rate_sync::{api_rows, setup, view};

const DAY_1: &str = "2026-10-29T04:00:00.000Z";
const DAY_2: &str = "2026-10-30T04:00:00.000Z";

async fn sync(pool: &PgPool, syncer: &RateSyncer) {
    syncer.sync(pool, &EventBus::default()).await.expect("sincronización");
}

async fn rate_events(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM business_events WHERE type = 'rate.changed'")
        .fetch_one(pool)
        .await
        .expect("eventos")
}

async fn last_error(pool: &PgPool, syncer: &RateSyncer, scope: &BusinessScope) -> Value {
    view(pool, syncer, scope).await["status"]["last_error"].clone()
}

#[sqlx::test]
async fn hardening_una_respuesta_mas_antigua_no_reemplaza_la_tasa(pool: PgPool) {
    let (scope, rates, syncer) = setup(&pool).await;
    rates.answer("41", DAY_2);
    sync(&pool, &syncer).await;
    rates.answer("40", DAY_1);
    sync(&pool, &syncer).await;
    assert_eq!(view(&pool, &syncer, &scope).await["rate"], 41);
    assert_eq!(api_rows(&pool).await.len(), 1);
    let error = last_error(&pool, &syncer, &scope).await;
    assert!(error.as_str().expect("motivo").contains("más antigua"), "{error}");
    assert_eq!(rate_events(&pool).await, 1);
}

#[sqlx::test]
async fn hardening_un_salto_de_mas_del_50_por_ciento_se_rechaza(pool: PgPool) {
    let (scope, rates, syncer) = setup(&pool).await;
    rates.answer("100", DAY_1);
    sync(&pool, &syncer).await;
    rates.answer("150.0001", DAY_2);
    sync(&pool, &syncer).await;
    assert_eq!(view(&pool, &syncer, &scope).await["rate"], 100);
    let error = last_error(&pool, &syncer, &scope).await;
    assert!(error.as_str().expect("motivo").contains("50 %"), "{error}");
    rates.answer("150", DAY_2);
    sync(&pool, &syncer).await;
    assert_eq!(view(&pool, &syncer, &scope).await["rate"], 150);
    assert_eq!(last_error(&pool, &syncer, &scope).await, Value::Null);
    assert_eq!(rate_events(&pool).await, 2);
}

#[sqlx::test]
async fn hardening_con_el_limite_en_cero_se_acepta_cualquier_salto(pool: PgPool) {
    let (scope, rates, _) = setup(&pool).await;
    let syncer = RateSyncer::new(rates.clone()).with_max_jump_percent(0);
    rates.answer("100", DAY_1);
    sync(&pool, &syncer).await;
    rates.answer("100000000", DAY_2);
    sync(&pool, &syncer).await;
    assert_eq!(view(&pool, &syncer, &scope).await["rate"], 100_000_000);
}

#[sqlx::test]
async fn hardening_un_aviso_que_no_se_completo_se_repite_en_la_siguiente_sincronizacion(pool: PgPool) {
    let (_, rates, syncer) = setup(&pool).await;
    rates.answer("40", DAY_1);
    sync(&pool, &syncer).await;
    assert_eq!(rate_events(&pool).await, 1);
    sqlx::query("UPDATE rate_sync_status SET announced_rate_id = NULL")
        .execute(&pool)
        .await
        .expect("simular un aviso sin completar");
    sync(&pool, &syncer).await;
    assert_eq!(rate_events(&pool).await, 2);
    sync(&pool, &syncer).await;
    assert_eq!(rate_events(&pool).await, 2);
}

#[sqlx::test]
async fn hardening_solo_se_reintenta_pronto_si_la_api_no_respondio(pool: PgPool) {
    let (_, rates, syncer) = setup(&pool).await;
    sync(&pool, &syncer).await;
    assert!(syncer.should_retry_soon(), "la API no respondió");
    rates.answer("100", DAY_1);
    sync(&pool, &syncer).await;
    assert!(!syncer.should_retry_soon(), "tasa registrada");
    rates.answer("900", DAY_2);
    sync(&pool, &syncer).await;
    assert!(
        !syncer.should_retry_soon(),
        "tasa rechazada por el salto: esperar al ciclo normal"
    );
    rates.fail();
    sync(&pool, &syncer).await;
    assert!(syncer.should_retry_soon(), "la API volvió a fallar");
}
