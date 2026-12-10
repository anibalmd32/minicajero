#![allow(clippy::expect_used, clippy::panic, dead_code)]

mod support;

use std::time::{Duration, Instant};

use minicajero_server::events::{self, DeviceRevokedPayload, Event, EventBus, PendingEvents};
use minicajero_server::scope::{BusinessId, BusinessScope, DeviceId};
use rocket::tokio::sync::broadcast::error::TryRecvError;
use sqlx::PgPool;
use support::live::LiveServer;
use support::ws::{Frame, WsClient};

fn marker() -> Event {
    Event::DeviceRevoked(DeviceRevokedPayload { id: DeviceId::new() })
}

async fn business(pool: &PgPool, email: &str) -> (String, BusinessScope) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (token, body) = support::auth::activated_business(&client, pool, email).await;
    let id = body["session"]["business"]["id"]
        .as_str()
        .expect("id")
        .parse()
        .expect("uuid");
    (token, BusinessScope::system(BusinessId(id)))
}

async fn connect(server: &LiveServer, token: &str, since: Option<i64>) -> WsClient {
    let path = since.map_or_else(
        || "/api/v1/realtime".to_owned(),
        |since| format!("/api/v1/realtime?since={since}"),
    );
    let bearer = format!("Bearer {token}");
    WsClient::connect(server.port, &path, &[("Authorization", &bearer)])
        .await
        .expect("conexión")
}

#[sqlx::test]
async fn realtime_una_transaccion_revertida_no_deja_evento_ni_lo_difunde(pool: PgPool) {
    let (_, scope) = business(&pool, "a@b.co").await;
    let bus = EventBus::default();
    let mut receiver = bus.subscribe(scope.business_id());
    let mut tx = pool.begin().await.expect("transacción");
    let mut pending = PendingEvents::lock(&mut tx, &scope).await.expect("contador");
    pending.record(&mut tx, &scope, marker()).await.expect("evento");
    drop(pending);
    tx.rollback().await.expect("rollback");
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM business_events WHERE seq > 1")
        .fetch_one(&pool)
        .await
        .expect("conteo");
    assert_eq!(stored, 0);
    assert!(matches!(receiver.try_recv(), Err(TryRecvError::Empty)));
}

#[sqlx::test]
async fn realtime_veinte_escrituras_concurrentes_dan_seq_correlativos(pool: PgPool) {
    let (_, scope) = business(&pool, "a@b.co").await;
    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let pool = pool.clone();
            rocket::tokio::spawn(async move {
                let mut tx = pool.begin().await.expect("transacción");
                let recorded = events::record(&mut tx, &scope, marker()).await.expect("evento");
                tx.commit().await.expect("commit");
                recorded.seq
            })
        })
        .collect();
    let mut seqs = Vec::new();
    for task in tasks {
        seqs.push(task.await.expect("tarea"));
    }
    seqs.sort_unstable();
    assert_eq!(seqs, (2..=21).collect::<Vec<i64>>());
}

#[sqlx::test]
async fn realtime_un_cliente_conectado_recibe_el_evento_en_menos_de_200_ms(pool: PgPool) {
    let (token, scope) = business(&pool, "a@b.co").await;
    let server = LiveServer::start(&pool).await;
    let mut socket = connect(&server, &token, None).await;
    assert_eq!(socket.next_text().await["type"], "ready");
    let started = Instant::now();
    server.emit(&pool, &scope, marker()).await;
    let message = socket.next_text().await;
    assert!(
        started.elapsed() < Duration::from_millis(200),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(
        (message["type"].clone(), message["seq"].clone()),
        ("event".into(), 2.into())
    );
}

#[sqlx::test]
async fn realtime_al_reconectar_con_since_recibe_exactamente_los_siguientes(pool: PgPool) {
    let (token, scope) = business(&pool, "a@b.co").await;
    let server = LiveServer::start(&pool).await;
    for _ in 0..4 {
        server.emit(&pool, &scope, marker()).await;
    }
    let mut socket = connect(&server, &token, Some(2)).await;
    assert_eq!(socket.next_text().await["seq"], 5);
    for expected in 3..=5 {
        assert_eq!(socket.next_text().await["seq"], expected);
    }
    server.emit(&pool, &scope, marker()).await;
    assert_eq!(socket.next_text().await["seq"], 6);
    assert_eq!(socket.next(Duration::from_millis(200)).await, Frame::Timeout);
}

#[sqlx::test]
async fn realtime_un_dispositivo_de_a_nunca_recibe_eventos_de_b(pool: PgPool) {
    let (token_a, scope_a) = business(&pool, "a@b.co").await;
    let (_, scope_b) = business(&pool, "b@b.co").await;
    let server = LiveServer::start(&pool).await;
    let mut socket = connect(&server, &token_a, Some(1)).await;
    socket.next_text().await;
    server.emit(&pool, &scope_b, marker()).await;
    assert_eq!(socket.next(Duration::from_millis(300)).await, Frame::Timeout);
    let own = marker();
    server.emit(&pool, &scope_a, own.clone()).await;
    let message = socket.next_text().await;
    assert_eq!(message["event"], serde_json::to_value(own).expect("json"));
}
