#![allow(clippy::expect_used, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::events::{DeviceRevokedPayload, Event, record};
use minicajero_server::realtime::handshake::MAX_CLIENT_MESSAGE_BYTES;
use minicajero_server::repositories::businesses;
use minicajero_server::scope::DeviceId;
use rocket::tokio::time::timeout;
use serde_json::json;
use sqlx::PgPool;
use support::business::create_business;
use support::live::LiveServer;
use support::ws::{Frame, WsClient};

#[sqlx::test]
async fn hardening_el_bloqueo_del_cupo_no_detiene_a_quien_registra_un_evento(pool: PgPool) {
    let scope = create_business(&pool, "Bodega").await;
    let mut holder = pool.begin().await.expect("transacción");
    let max = businesses::lock_max_devices(&mut holder, &scope)
        .await
        .expect("bloqueo");
    assert_eq!(max, Some(5));
    let mut writer = pool.begin().await.expect("transacción");
    let event = Event::DeviceRevoked(DeviceRevokedPayload { id: DeviceId::new() });
    let recorded = timeout(Duration::from_secs(2), record(&mut writer, &scope, event)).await;
    let recorded = recorded.expect("registrar un evento no debe esperar al bloqueo del negocio");
    assert_eq!(recorded.expect("evento").seq, 1);
}

#[sqlx::test]
async fn hardening_un_mensaje_enorme_antes_de_hello_cierra_el_socket(pool: PgPool) {
    let server = LiveServer::start(&pool).await;
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &[])
        .await
        .expect("conexión");
    let token = "a".repeat(MAX_CLIENT_MESSAGE_BYTES * 2);
    socket
        .send_text(&json!({ "type": "hello", "token": token }).to_string())
        .await;
    let frame = socket.next(Duration::from_secs(3)).await;
    assert!(matches!(frame, Frame::Close(_) | Frame::Ended), "{frame:?}");
}
