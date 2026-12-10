#![allow(clippy::expect_used)]

use std::time::Duration;

use minicajero_server::services::exchange_rates::dolar_api::{DolarApiClient, OfficialRateSource};
use rocket::tokio::io::{AsyncReadExt, AsyncWriteExt};
use rocket::tokio::net::TcpListener;

const SAMPLE: &str =
    r#"[{"moneda":"USD","fuente":"oficial","promedio":888.8909,"fechaActualizacion":"2026-10-29T00:00:00-04:00"}]"#;

async fn serve_once(status: &'static str, content_type: &'static str, body: &'static str, delay: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("puerto local");
    let address = listener.local_addr().expect("dirección");
    rocket::tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.expect("conexión");
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request).await;
        rocket::tokio::time::sleep(delay).await;
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes()).await;
    });
    format!("http://{address}/v1/dolares")
}

async fn fetch(url: &str, timeout: Duration) -> Result<String, String> {
    let client = DolarApiClient::new(url, timeout).expect("cliente");
    client
        .fetch_official()
        .await
        .map(|official| official.rate.to_string())
        .map_err(|error| error.0)
}

const WAIT: Duration = Duration::from_secs(5);

#[rocket::async_test]
async fn exchange_rates_cliente_respuesta_valida() {
    let url = serve_once("200 OK", "application/json", SAMPLE, Duration::ZERO).await;
    assert_eq!(fetch(&url, WAIT).await, Ok("888.8909".to_owned()));
}

#[rocket::async_test]
async fn exchange_rates_cliente_estado_de_error() {
    let url = serve_once("503 Service Unavailable", "text/plain", "caída", Duration::ZERO).await;
    assert!(fetch(&url, WAIT).await.expect_err("error").contains("estado 503"));
}

#[rocket::async_test]
async fn exchange_rates_cliente_cuerpo_que_no_es_json() {
    let url = serve_once("200 OK", "text/html", "<html>", Duration::ZERO).await;
    assert!(fetch(&url, WAIT).await.expect_err("error").contains("no es JSON"));
}

#[rocket::async_test]
async fn exchange_rates_cliente_tiempo_agotado() {
    let url = serve_once("200 OK", "application/json", SAMPLE, Duration::from_millis(500)).await;
    let error = fetch(&url, Duration::from_millis(50)).await.expect_err("error");
    assert!(error.contains("no respondió a tiempo"), "{error}");
}

#[rocket::async_test]
async fn exchange_rates_cliente_sin_conexion() {
    let error = fetch("http://127.0.0.1:1/v1/dolares", WAIT).await.expect_err("error");
    assert!(error.contains("Sin conexión"), "{error}");
}
