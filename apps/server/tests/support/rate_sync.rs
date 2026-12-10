use std::sync::Arc;

use minicajero_server::scope::BusinessScope;
use minicajero_server::services::exchange_rates::{RateSyncer, overview};
use serde_json::Value;
use sqlx::PgPool;

use super::rates::FakeRates;

pub async fn setup(pool: &PgPool) -> (BusinessScope, Arc<FakeRates>, RateSyncer) {
    let scope = super::business::create_business(pool, "Bodega").await;
    let rates = FakeRates::offline();
    let syncer = RateSyncer::new(rates.clone());
    (scope, rates, syncer)
}

pub async fn view(pool: &PgPool, syncer: &RateSyncer, scope: &BusinessScope) -> Value {
    let mut conn = pool.acquire().await.expect("conexión");
    serde_json::to_value(overview(&mut conn, syncer, scope).await.expect("resumen")).expect("json")
}

pub async fn api_rows(pool: &PgPool) -> Vec<(i64, time::OffsetDateTime)> {
    sqlx::query_as("SELECT (rate * 10000)::BIGINT, last_checked_at FROM exchange_rates ORDER BY created_at")
        .fetch_all(pool)
        .await
        .expect("tasas")
}
