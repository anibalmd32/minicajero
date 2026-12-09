#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::repositories::counters;
use minicajero_server::scope::BusinessScope;
use sqlx::PgPool;

const CONCURRENT_CALLS: i64 = 50;

async fn next_invoice_number_committed(pool: PgPool, scope: BusinessScope) -> i64 {
    let mut tx = pool.begin().await.expect("transacción");
    let number = counters::next_invoice_number(&mut tx, &scope).await.expect("número");
    tx.commit().await.expect("commit");
    number
}

#[sqlx::test]
async fn counters_cincuenta_llamadas_concurrentes_devuelven_1_a_50(pool: PgPool) {
    let scope = support::business::create_business(&pool, "Bodega A").await;
    let tasks: Vec<_> = (0..CONCURRENT_CALLS)
        .map(|_| rocket::tokio::spawn(next_invoice_number_committed(pool.clone(), scope)))
        .collect();
    let mut numbers = Vec::new();
    for task in tasks {
        numbers.push(task.await.expect("tarea"));
    }
    numbers.sort_unstable();
    assert_eq!(numbers, (1..=CONCURRENT_CALLS).collect::<Vec<_>>());
}

#[sqlx::test]
async fn counters_de_dos_negocios_son_independientes(pool: PgPool) {
    let first = support::business::create_business(&pool, "Bodega A").await;
    let second = support::business::create_business(&pool, "Bodega B").await;
    for expected in 1..=3 {
        assert_eq!(next_invoice_number_committed(pool.clone(), first).await, expected);
    }
    assert_eq!(next_invoice_number_committed(pool.clone(), second).await, 1);
    let mut tx = pool.begin().await.expect("transacción");
    assert_eq!(counters::next_event_seq(&mut tx, &second).await.expect("seq"), 1);
    assert_eq!(counters::next_event_seq(&mut tx, &first).await.expect("seq"), 1);
}

#[sqlx::test]
async fn counters_una_transaccion_revertida_no_consume_numero(pool: PgPool) {
    let scope = support::business::create_business(&pool, "Bodega A").await;
    let mut tx = pool.begin().await.expect("transacción");
    assert_eq!(counters::next_invoice_number(&mut tx, &scope).await.expect("número"), 1);
    tx.rollback().await.expect("rollback");
    assert_eq!(next_invoice_number_committed(pool, scope).await, 1);
}
