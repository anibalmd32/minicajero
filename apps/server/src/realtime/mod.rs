//! WebSocket `/api/v1/realtime?since=<seq>` (ADR-0014).
//!
//! Autenticación: cookie en la web (con `Origin` permitido) o `Authorization: Bearer`; en Tauri, primer mensaje
//! `{ "type": "hello", "token": … }` antes de 5 s. El servidor envía `ready`, los eventos pendientes desde
//! `since` y luego los en vivo, en orden de `seq` y sin huecos; `resync` si el cursor es más viejo que lo
//! guardado (7 días); `ping` cada 25 s.
//!
//! Códigos de cierre: 4001 sesión no válida o revocada, 4002 falta `hello`, 4003 más de 3 conexiones del
//! dispositivo, 4004 mensaje fuera del protocolo, 4005 `Origin` no permitido, 1011 error interno.

pub mod connections;
pub mod feed;
pub mod handshake;
pub mod socket;
