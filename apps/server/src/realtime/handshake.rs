//! Apertura y cierre del WebSocket: `hello` de Tauri y cierre con código propio.

use std::time::Duration;

use rocket::futures::StreamExt;
use rocket_ws::frame::{CloseCode, CloseFrame};
use rocket_ws::stream::DuplexStream;
use rocket_ws::{Config, Message};
use sqlx::PgPool;

use super::connections::ConnectionRegistry;
use crate::events::{ClientMessage, close_codes};
use crate::services::device_sessions::{AuthenticatedDevice, authenticate};

/// Plazo para recibir `hello`.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(5);

/// Tamaño máximo de un mensaje o trama que envía el cliente.
pub const MAX_CLIENT_MESSAGE_BYTES: usize = 4096;

/// Motivo de cierre: código y texto.
pub type CloseReason = (u16, &'static str);

pub const SESSION_CLOSED: CloseReason = (close_codes::SESSION, "Sesión no válida o revocada");
pub const HELLO_MISSING: CloseReason = (close_codes::HELLO_TIMEOUT, "Falta hello");
pub const TOO_MANY: CloseReason = (close_codes::TOO_MANY_CONNECTIONS, "Demasiadas conexiones");
pub const PROTOCOL: CloseReason = (close_codes::PROTOCOL, "Mensaje no válido");
pub const SERVER_ERROR: CloseReason = (1011, "Error interno");

/// Cierra con un código de la aplicación.
pub async fn close(stream: &mut DuplexStream, (code, reason): CloseReason) -> rocket_ws::result::Result<()> {
    let frame = CloseFrame {
        code: CloseCode::from(code),
        reason: reason.into(),
    };
    stream.close(Some(frame)).await
}

/// Lee un mensaje del cliente. `None` si no es JSON del protocolo.
pub fn parse_client(message: &Message) -> Option<ClientMessage> {
    match message {
        Message::Text(text) => serde_json::from_str(text).ok(),
        _ => None,
    }
}

/// Límites de lo que el cliente puede enviar: solo `hello` y `pong`. Sin esto el valor por defecto es 64 MiB por
/// mensaje, también antes de autenticar.
pub fn socket_config() -> Config {
    Config {
        max_message_size: Some(MAX_CLIENT_MESSAGE_BYTES),
        max_frame_size: Some(MAX_CLIENT_MESSAGE_BYTES),
        ..Config::default()
    }
}

/// Espera `{ "type": "hello", "token": … }` y autentica el dispositivo. Ocupa una plaza de espera mientras
/// tanto: sin plazas libres cierra con «Demasiadas conexiones».
pub async fn await_hello(
    stream: &mut DuplexStream,
    pool: &PgPool,
    connections: &ConnectionRegistry,
) -> Result<AuthenticatedDevice, CloseReason> {
    let _waiting = connections.acquire_handshake().ok_or(TOO_MANY)?;
    let first = rocket::tokio::time::timeout(HELLO_TIMEOUT, stream.next())
        .await
        .map_err(|_| HELLO_MISSING)?;
    let Some(Ok(message)) = first else {
        return Err(PROTOCOL);
    };
    let Some(ClientMessage::Hello { token }) = parse_client(&message) else {
        return Err(PROTOCOL);
    };
    match authenticate(pool, &token).await {
        Ok(Some(device)) => Ok(device),
        Ok(None) => Err(SESSION_CLOSED),
        Err(_) => Err(SERVER_ERROR),
    }
}
