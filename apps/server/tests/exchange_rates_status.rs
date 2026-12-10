#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::events::EventBus;
use minicajero_server::scope::BusinessScope;
use sqlx::PgPool;
use support::rate_sync::{setup, view};
use support::rates::API_DATE;

#[sqlx::test]
async fn exchange_rates_desactualizada_tras_6_horas(pool: PgPool) {
    let (_, rates, syncer) = setup(&pool).await;
    rates.answer("40", API_DATE);
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    sqlx::query("UPDATE rate_sync_status SET last_success_at = now() - interval '6 hours 1 second'")
        .execute(&pool)
        .await
        .expect("antigüedad");
    let scope = support::business::create_business(&pool, "Otra").await;
    assert_eq!(view(&pool, &syncer, &scope).await["status"]["stale"], true);
}

#[sqlx::test]
async fn exchange_rates_la_tasa_nueva_avisa_solo_a_los_negocios_en_auto(pool: PgPool) {
    let (auto, rates, syncer) = setup(&pool).await;
    let manual = support::business::create_business(&pool, "Manual").await;
    sqlx::query("UPDATE businesses SET rate_mode = 'manual' WHERE id = $1")
        .bind(manual.business_id().0)
        .execute(&pool)
        .await
        .expect("modo");
    rates.answer("40", API_DATE);
    syncer.sync(&pool, &EventBus::default()).await.expect("sincronización");
    syncer.sync(&pool, &EventBus::default()).await.expect("sin cambios");
    let count = |scope: BusinessScope| {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM business_events WHERE business_id = $1 AND type = 'rate.changed'",
        )
        .bind(scope.business_id().0)
        .fetch_one(&pool)
    };
    assert_eq!(
        (count(auto).await.expect("auto"), count(manual).await.expect("manual")),
        (1, 0)
    );
}
