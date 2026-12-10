use serde::Serialize;
use time::OffsetDateTime;
use ts_rs::TS;

use crate::models::Platform;
use crate::scope::DeviceId;

/// Código para vincular otro dispositivo. Vale 10 minutos y un solo uso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LinkCodeBody {
    /// 8 caracteres de base32 de Crockford.
    pub code: String,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub expires_at: OffsetDateTime,
    /// Enlace para el QR: `<dominio>/vincular#c=<código>`.
    pub url: String,
}

/// Dispositivo vinculado al negocio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DeviceBody {
    pub id: DeviceId,
    pub name: String,
    pub platform: Platform,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub last_seen_at: OffsetDateTime,
    /// Es el dispositivo que hace la petición.
    pub current: bool,
}
