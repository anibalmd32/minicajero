#![allow(clippy::expect_used, clippy::panic, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::events::{self, DeviceRevokedPayload, Event, RecordedEvent};
use minicajero_server::scope::{BusinessId, BusinessScope, DeviceId};
use sqlx::PgPool;
use support::live::LiveServer;
use support::ws::{Frame, WsClient};

async fn committed_without_publish(pool: &PgPool, scope: &BusinessScope) -> RecordedEvent {
    let mut tx = pool.begin().await.expect("transacción");
    let event = Event::DeviceRevoked(DeviceRevokedPayload { id: DeviceId::new() });
    let recorded = events::record(&mut tx, scope, event).await.expect("evento");
    tx.commit().await.expect("commit");
    recorded
}

#[sqlx::test]
async fn realtime_un_evento_publicado_antes_que_el_anterior_no_deja_huecos_ni_duplicados(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (token, body) = support::auth::activated_business(&client, &pool, "a@b.co").await;
    let id = body["session"]["business"]["id"]
        .as_str()
        .expect("id")
        .parse()
        .expect("uuid");
    let scope = BusinessScope::system(BusinessId(id));
    let server = LiveServer::start(&pool).await;
    let bearer = format!("Bearer {token}");
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime?since=1", &[("Authorization", &bearer)])
        .await
        .expect("conexión");
    assert_eq!(socket.next_text().await["seq"], 1);
    let second = committed_without_publish(&pool, &scope).await;
    let third = committed_without_publish(&pool, &scope).await;
    server.bus.publish(vec![third]);
    assert_eq!(socket.next_text().await["seq"], 2);
    assert_eq!(socket.next_text().await["seq"], 3);
    server.bus.publish(vec![second]);
    assert_eq!(socket.next(Duration::from_millis(300)).await, Frame::Timeout);
}
