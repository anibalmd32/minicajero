//! Emisión de sesiones de dispositivo: token opaco de 32 bytes; en la base solo su SHA-256.

use sqlx::PgConnection;

use crate::errors::ApiError;
use crate::models::{DeviceOrigin, Platform};
use crate::repositories::devices::{self, NewDevice};
use crate::scope::{BusinessScope, DeviceId, UserId};
use crate::security::secrets::{base64url, random_bytes, sha256};

const TOKEN_BYTES: usize = 32;

/// Dispositivo que se da de alta.
pub struct DeviceRequest<'a> {
    pub user_id: Option<UserId>,
    pub name: &'a str,
    pub platform: Platform,
    pub origin: DeviceOrigin,
}

/// Sesión emitida: el token se entrega una sola vez.
pub struct IssuedSession {
    pub device_id: DeviceId,
    pub token: String,
}

/// Hash con el que se busca un token recibido.
pub fn token_hash(token: &str) -> Vec<u8> {
    sha256(token.as_bytes())
}

/// Crea el dispositivo y su token dentro de la transacción del llamador.
/// El llamador comprueba antes el cupo de dispositivos del negocio.
pub async fn issue_device_session(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    request: &DeviceRequest<'_>,
) -> Result<IssuedSession, ApiError> {
    let token = base64url(&random_bytes::<TOKEN_BYTES>()?);
    let hash = token_hash(&token);
    let device = NewDevice {
        user_id: request.user_id,
        name: request.name,
        platform: request.platform,
        origin: request.origin,
        token_hash: &hash,
    };
    let device_id = devices::insert(conn, scope, &device).await?;
    Ok(IssuedSession { device_id, token })
}
