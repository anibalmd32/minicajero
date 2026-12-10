use rocket::http::{ContentType, Header, Status};
use rocket::local::asynchronous::Client;
use serde_json::Value;

use super::auth::bearer;

const SCHEMA: &str = include_str!("legacy_schema.sql");
const DATA: &str = include_str!("legacy_data.sql");
const BOUNDARY: &str = "limite-minicajero-prueba";

/// Bytes de un respaldo de 1.x creado con `rusqlite` con el esquema final (versión 7) y, si `with_data`, los datos
/// de ejemplo. `extra` se ejecuta al final (para dañar o cambiar la versión).
pub fn backup(with_data: bool, extra: &str) -> Vec<u8> {
    let path = std::env::temp_dir().join(format!("respaldo-prueba-{}.sqlite", uuid::Uuid::now_v7()));
    let conn = rusqlite::Connection::open(&path).expect("sqlite");
    conn.execute_batch(SCHEMA).expect("esquema");
    if with_data {
        conn.execute_batch(DATA).expect("datos");
    }
    conn.execute_batch(extra).expect("extra");
    drop(conn);
    let bytes = std::fs::read(&path).expect("lectura");
    std::fs::remove_file(&path).expect("borrar");
    bytes
}

fn multipart(bytes: &[u8]) -> Vec<u8> {
    let head = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"respaldo.sqlite\"\r\nContent-Type: application/octet-stream\r\n\r\n"
    );
    let mut body = head.into_bytes();
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

/// `POST /api/v1/import/legacy` con el archivo.
pub async fn import(client: &Client, token: &str, bytes: &[u8], key: Option<&str>) -> (Status, Value) {
    let content_type = ContentType::new("multipart", "form-data").with_params(("boundary", BOUNDARY));
    let mut request = client
        .post("/api/v1/import/legacy")
        .header(bearer(token))
        .header(content_type)
        .body(multipart(bytes));
    if let Some(key) = key {
        request = request.header(Header::new("Idempotency-Key", key.to_owned()));
    }
    let response = request.dispatch().await;
    let status = response.status();
    (status, response.into_json().await.unwrap_or(Value::Null))
}
