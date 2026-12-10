use rocket::http::{ContentType, Header, Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::Value;

use super::auth::bearer;

/// Respuesta de una petición con `Idempotency-Key`.
pub struct Keyed {
    pub status: Status,
    pub body: Value,
    pub replayed: bool,
}

/// Petición autenticada con `Idempotency-Key` y cuerpo JSON opcional.
pub async fn send_keyed(
    client: &Client,
    method: Method,
    path: &str,
    token: &str,
    key: &str,
    body: Option<&Value>,
) -> Keyed {
    let mut request = client
        .req(method, path.to_owned())
        .header(bearer(token))
        .header(Header::new("Idempotency-Key", key.to_owned()));
    if let Some(body) = body {
        request = request.header(ContentType::JSON).body(body.to_string());
    }
    let response = request.dispatch().await;
    let status = response.status();
    let replayed = response.headers().get_one("Idempotent-Replayed") == Some("true");
    let body = response.into_json::<Value>().await.unwrap_or(Value::Null);
    Keyed { status, body, replayed }
}

/// Clave nueva (UUID v7 en texto).
pub fn new_key() -> String {
    uuid::Uuid::now_v7().to_string()
}
