//! Recuperación de cuentas desde `mc-admin`: restablecer la contraseña del dueño y revocar dispositivos.
//! `mc-admin` es otro proceso: los eventos quedan en el libro y los WebSocket abiertos se cierran en su
//! siguiente latido.

use sqlx::{PgConnection, PgPool};

use crate::db;
use crate::errors::ApiError;
use crate::events::PendingEvents;
use crate::repositories::devices::{self, DeviceRow};
use crate::repositories::{link_codes, users};
use crate::scope::{BusinessId, BusinessScope, DeviceId};
use crate::security::password::hash_password;
use crate::security::secrets::{base64url, random_bytes};
use crate::services::device_sessions::announce_revoked;

const TEMPORARY_PASSWORD_BYTES: usize = 12;

/// Resultado de restablecer una contraseña. La temporal se muestra una sola vez y no se guarda.
pub struct PasswordReset {
    pub temporary_password: String,
    pub revoked_devices: usize,
}

async fn lock_ledger(conn: &mut PgConnection, scope: &BusinessScope) -> Result<PendingEvents, ApiError> {
    PendingEvents::lock(conn, scope).await
}

/// Pone una contraseña temporal al usuario de ese correo, revoca todos los dispositivos de su negocio y borra
/// los códigos de vínculo abiertos. `None` si no hay ningún usuario con ese correo.
pub async fn reset_password(pool: &PgPool, email: &str) -> Result<Option<PasswordReset>, ApiError> {
    let found = users::find_credentials(&mut *pool.acquire().await?, email.trim()).await?;
    let Some(user) = found else {
        return Ok(None);
    };
    let temporary_password = base64url(&random_bytes::<TEMPORARY_PASSWORD_BYTES>()?);
    let hash = hash_password(temporary_password.clone()).await?;
    let scope = BusinessScope::system(user.business_id);
    let mut tx = db::begin(pool).await?;
    let mut pending = lock_ledger(&mut tx, &scope).await?;
    users::update_password(&mut tx, &scope, user.id, &hash).await?;
    let revoked = devices::revoke_all_except(&mut tx, &scope, None).await?;
    link_codes::delete_open(&mut tx, &scope).await?;
    announce_revoked(&mut tx, &mut pending, &scope, &revoked).await?;
    db::commit(tx).await?;
    Ok(Some(PasswordReset {
        temporary_password,
        revoked_devices: revoked.len(),
    }))
}

/// Dispositivos activos de un negocio.
pub async fn list_devices(pool: &PgPool, business: BusinessId) -> Result<Vec<DeviceRow>, ApiError> {
    let mut conn = pool.acquire().await?;
    Ok(devices::list_active(&mut conn, &BusinessScope::system(business)).await?)
}

/// Revoca un dispositivo por su id y libera su cupo. `false` si no existe o ya estaba revocado.
pub async fn revoke_device(pool: &PgPool, id: DeviceId) -> Result<bool, ApiError> {
    let mut tx = db::begin(pool).await?;
    let Some(business) = devices::find_business(&mut tx, id).await? else {
        return Ok(false);
    };
    let scope = BusinessScope::system(business);
    let mut pending = lock_ledger(&mut tx, &scope).await?;
    if !devices::revoke(&mut tx, &scope, id).await? {
        return Ok(false);
    }
    announce_revoked(&mut tx, &mut pending, &scope, &[id]).await?;
    db::commit(tx).await?;
    Ok(true)
}
