#![allow(clippy::expect_used, clippy::panic, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::scope::DeviceId;
use minicajero_server::services::device_sessions::authenticate;
use minicajero_server::services::devices::revoke_device;
use rocket::http::Status;
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body};
use support::live::LiveServer;
use support::ws::{Frame, WsClient};

async fn owner_and_phone(pool: &PgPool) -> (String, String, DeviceId) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (owner, _) = activated_business(&client, pool, "a@b.co").await;
    let (status, body) = login(&client, &login_body("a@b.co", PASSWORD, "android")).await;
    assert_eq!(status, Status::Created);
    let phone = body["token"].as_str().expect("token").to_owned();
    let id = body["session"]["device"]["id"]
        .as_str()
        .expect("id")
        .parse()
        .expect("uuid");
    (owner, phone, DeviceId(id))
}

#[sqlx::test]
async fn realtime_tauri_se_autentica_con_hello(pool: PgPool) {
    let (owner, _, _) = owner_and_phone(&pool).await;
    let server = LiveServer::start(&pool).await;
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &[("Origin", "tauri://localhost")])
        .await
        .expect("conexión");
    socket
        .send_text(&serde_json::json!({ "type": "hello", "token": owner }).to_string())
        .await;
    let ready = socket.next_text().await;
    assert_eq!(
        (ready["type"].clone(), ready["seq"].clone()),
        ("ready".into(), 2.into())
    );
    let mut bad = WsClient::connect(server.port, "/api/v1/realtime", &[])
        .await
        .expect("conexión");
    bad.send_text(r#"{"type":"hello","token":"falso"}"#).await;
    assert_eq!(bad.next(Duration::from_secs(2)).await, Frame::Close(4001));
}

#[sqlx::test]
async fn realtime_sin_hello_cierra_con_4002(pool: PgPool) {
    let server = LiveServer::start(&pool).await;
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &[])
        .await
        .expect("conexión");
    assert_eq!(socket.next(Duration::from_secs(7)).await, Frame::Close(4002));
}

#[sqlx::test]
async fn realtime_revocar_un_dispositivo_cierra_su_websocket(pool: PgPool) {
    let (owner, phone, phone_id) = owner_and_phone(&pool).await;
    let server = LiveServer::start(&pool).await;
    let bearer = format!("Bearer {phone}");
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &[("Authorization", &bearer)])
        .await
        .expect("conexión");
    socket.next_text().await;
    let owner_device = authenticate(&pool, &owner).await.expect("consulta").expect("dueño");
    revoke_device(&pool, &server.bus, &owner_device, phone_id, None)
        .await
        .expect("revocar");
    let event = socket.next_text().await;
    assert_eq!(event["event"]["type"], "device.revoked");
    assert_eq!(socket.next(Duration::from_secs(2)).await, Frame::Close(4001));
}

#[sqlx::test]
async fn realtime_un_cuarto_websocket_del_mismo_dispositivo_cierra_con_4003(pool: PgPool) {
    let (owner, _, _) = owner_and_phone(&pool).await;
    let server = LiveServer::start(&pool).await;
    let bearer = format!("Bearer {owner}");
    let mut open = Vec::new();
    for _ in 0..3 {
        let mut socket = WsClient::connect(server.port, "/api/v1/realtime", &[("Authorization", &bearer)])
            .await
            .expect("conexión");
        assert_eq!(socket.next_text().await["type"], "ready");
        open.push(socket);
    }
    let mut fourth = WsClient::connect(server.port, "/api/v1/realtime", &[("Authorization", &bearer)])
        .await
        .expect("conexión");
    assert_eq!(fourth.next(Duration::from_secs(2)).await, Frame::Close(4003));
}

#[sqlx::test]
async fn realtime_cursor_mas_viejo_que_lo_guardado_pide_resync(pool: PgPool) {
    let (owner, _, _) = owner_and_phone(&pool).await;
    sqlx::query("DELETE FROM business_events WHERE seq = 1")
        .execute(&pool)
        .await
        .expect("borrar");
    let server = LiveServer::start(&pool).await;
    let bearer = format!("Bearer {owner}");
    let mut socket = WsClient::connect(server.port, "/api/v1/realtime?since=0", &[("Authorization", &bearer)])
        .await
        .expect("conexión");
    socket.next_text().await;
    let resync = socket.next_text().await;
    assert_eq!(
        (resync["type"].clone(), resync["seq"].clone()),
        ("resync".into(), 2.into())
    );
}

#[sqlx::test]
async fn realtime_un_origin_ajeno_no_abre_el_websocket(pool: PgPool) {
    let server = LiveServer::start(&pool).await;
    let refused = WsClient::connect(server.port, "/api/v1/realtime", &[("Origin", "https://malicioso.test")]).await;
    assert!(refused.err().is_some_and(|status| status.contains("403")));
}
