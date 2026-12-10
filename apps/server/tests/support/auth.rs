use minicajero_server::services::activation::keys::{KeyOptions, create_key};
use rocket::http::{ContentType, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

pub const PASSWORD: &str = "clave-segura-1";

/// Crea una clave de activación y devuelve su texto.
pub async fn new_key(pool: &PgPool) -> String {
    let options = KeyOptions {
        email: None,
        max_devices: 5,
        expires_days: None,
    };
    create_key(pool, options).await.expect("clave").plaintext
}

/// Cuerpo de activación con un dispositivo de Windows.
pub fn activation_body(key: &str, email: &str) -> Value {
    json!({
        "key": key,
        "email": email,
        "password": PASSWORD,
        "business_name": "Bodega La Esquina",
        "device_name": "Caja 1",
        "platform": "windows"
    })
}

/// `POST /api/v1/auth/activate` y su respuesta.
pub async fn activate(client: &Client, body: &Value) -> (Status, Value) {
    let response = client
        .post("/api/v1/auth/activate")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .await;
    let status = response.status();
    (status, response.into_json::<Value>().await.unwrap_or(Value::Null))
}

/// Activa un negocio nuevo y devuelve el token de su primer dispositivo y la respuesta completa.
pub async fn activated_business(client: &Client, pool: &PgPool, email: &str) -> (String, Value) {
    let key = new_key(pool).await;
    let (status, body) = activate(client, &activation_body(&key, email)).await;
    assert_eq!(status, Status::Created, "{body}");
    let token = body["token"].as_str().expect("token").to_owned();
    (token, body)
}
