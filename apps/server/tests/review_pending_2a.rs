#![allow(clippy::expect_used, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::services::exchange_rates::scheduler::{
    RATE_RETRY_INTERVAL, RATE_SYNC_INTERVAL, next_sync_delay,
};
use rocket::http::{Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::keyed::{new_key, send_keyed};
use support::rate_api::setup;
use support::rates::API_DATE;

#[test]
fn pendientes_2a_tras_un_fallo_la_tasa_se_reintenta_a_los_5_minutos() {
    assert_eq!(next_sync_delay(false), RATE_RETRY_INTERVAL);
    assert_eq!(RATE_RETRY_INTERVAL, Duration::from_secs(300));
    assert_eq!(next_sync_delay(true), RATE_SYNC_INTERVAL);
}

#[sqlx::test]
async fn pendientes_2a_reintentar_el_modo_durante_la_sincronizacion_no_da_500(pool: PgPool) {
    let (client, token, rates) = setup(&pool).await;
    rates.answer("40", API_DATE);
    rates.slow(Duration::from_millis(400));
    let key = new_key();
    let body = json!({ "mode": "auto" });
    let path = "/api/v1/exchange-rate/mode";
    let (first, second) = rocket::tokio::join!(
        send_keyed(&client, Method::Put, path, &token, &key, Some(&body)),
        send_keyed(&client, Method::Put, path, &token, &key, Some(&body))
    );
    for response in [&first, &second] {
        assert!(
            [Status::Ok, Status::Conflict].contains(&response.status),
            "{}",
            response.body
        );
    }
    assert!(first.status == Status::Ok || second.status == Status::Ok);
    let again = send_keyed(&client, Method::Put, path, &token, &key, Some(&body)).await;
    assert_eq!((again.status, again.replayed), (Status::Ok, true));
}

#[sqlx::test]
async fn pendientes_2a_reintentar_la_actualizacion_durante_la_sincronizacion_no_da_500(pool: PgPool) {
    let (client, token, rates) = setup(&pool).await;
    rates.answer("40", API_DATE);
    rates.slow(Duration::from_millis(400));
    let key = new_key();
    let path = "/api/v1/exchange-rate/refresh";
    let (first, second) = rocket::tokio::join!(
        send_keyed(&client, Method::Post, path, &token, &key, None),
        send_keyed(&client, Method::Post, path, &token, &key, None)
    );
    let statuses = [first.status, second.status];
    assert!(
        statuses.iter().all(|status| *status != Status::InternalServerError),
        "{statuses:?}"
    );
    let again = send_keyed(&client, Method::Post, path, &token, &key, None).await;
    assert_eq!((again.status, again.replayed), (Status::Ok, true));
}

async fn serve_capturing(response: String) -> (String, rocket::tokio::sync::oneshot::Receiver<String>) {
    use rocket::tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = rocket::tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("puerto");
    let address = listener.local_addr().expect("dirección");
    let (sender, receiver) = rocket::tokio::sync::oneshot::channel();
    rocket::tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.expect("conexión");
        let mut request = [0_u8; 2048];
        let read = stream.read(&mut request).await.unwrap_or(0);
        let _ = sender.send(String::from_utf8_lossy(&request[..read]).into_owned());
        let _ = stream.write_all(response.as_bytes()).await;
    });
    (format!("http://{address}/v1/dolares"), receiver)
}

#[rocket::async_test]
async fn pendientes_2a_el_cliente_de_tasas_no_sigue_redirecciones_y_se_identifica() {
    use minicajero_server::services::exchange_rates::dolar_api::{DolarApiClient, OfficialRateSource};
    let redirect =
        "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/otra\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (url, request) = serve_capturing(redirect.to_owned()).await;
    let client = DolarApiClient::new(&url, Duration::from_secs(5)).expect("cliente");
    let error = client.fetch_official().await.expect_err("sin redirecciones").0;
    assert!(error.contains("estado 302"), "{error}");
    let request = request.await.expect("petición").to_lowercase();
    assert!(request.contains("user-agent: minicajero\r\n"), "{request}");
}
