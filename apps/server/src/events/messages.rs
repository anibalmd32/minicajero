use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use ts_rs::TS;

use super::Event;

/// Mensaje del servidor por el WebSocket `/api/v1/realtime`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ServerMessage {
    /// Conexión lista; `seq` es el último evento del negocio al conectar.
    Ready { seq: i64 },
    /// Un evento del libro, en orden de `seq` y sin huecos.
    Event {
        seq: i64,
        event: Event,
        #[serde(with = "time::serde::rfc3339")]
        #[ts(type = "string")]
        created_at: OffsetDateTime,
    },
    /// El cursor es más viejo que lo guardado (7 días): el cliente debe recargar sus datos.
    /// Después llegan los eventos nuevos desde `seq`.
    Resync { seq: i64 },
    /// Latido cada 25 s.
    Ping,
}

/// Mensaje del cliente.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ClientMessage {
    /// Autenticación de Tauri: primer mensaje, antes de 5 s.
    Hello { token: String },
    /// Respuesta opcional al latido.
    Pong,
}

/// Códigos de cierre del WebSocket.
pub mod close_codes {
    /// Sesión inexistente, vencida o revocada.
    pub const SESSION: u16 = 4001;
    /// No llegó `hello` en 5 s.
    pub const HELLO_TIMEOUT: u16 = 4002;
    /// El dispositivo ya tiene 3 conexiones abiertas.
    pub const TOO_MANY_CONNECTIONS: u16 = 4003;
    /// Mensaje que no sigue el protocolo.
    pub const PROTOCOL: u16 = 4004;
    /// `Origin` no permitido.
    pub const ORIGIN: u16 = 4005;
}
