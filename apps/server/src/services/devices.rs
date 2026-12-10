//! Dispositivos del negocio: listar, renombrar y revocar.

use minicajero_domain::validation::{StringOptions, Validator};
use rocket::serde::json::Value;
use sqlx::PgPool;

use crate::db;
use crate::dto::devices::DeviceBody;
use crate::errors::ApiError;
use crate::events::{EventBus, PendingEvents};
use crate::models::Platform;
use crate::repositories::devices::{self, DeviceRow};
use crate::scope::DeviceId;
use crate::services::device_sessions::{AuthenticatedDevice, announce_revoked};
use crate::services::inputs::as_object;

const DEVICE_NAME_MAX_LENGTH: usize = 60;

fn not_found() -> ApiError {
    ApiError::NotFound("No existe ese dispositivo".into())
}

fn to_body(row: DeviceRow, current: DeviceId) -> DeviceBody {
    DeviceBody {
        current: row.id == current,
        id: row.id,
        name: row.name,
        platform: Platform::parse(&row.platform).unwrap_or(Platform::Web),
        created_at: row.created_at,
        last_seen_at: row.last_seen_at,
    }
}

/// Dispositivos activos del negocio, marcando el actual.
pub async fn list_devices(pool: &PgPool, device: &AuthenticatedDevice) -> Result<Vec<DeviceBody>, ApiError> {
    let mut conn = pool.acquire().await?;
    let rows = devices::list_active(&mut conn, &device.scope).await?;
    Ok(rows.into_iter().map(|row| to_body(row, device.device_id)).collect())
}

/// Lee `{ name }` de `PATCH /devices/:id`.
pub fn parse_rename(body: &Value) -> Result<String, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let name = validator.required_string("name", &StringOptions::max(DEVICE_NAME_MAX_LENGTH));
    validator.finish()?;
    Ok(name)
}

/// Cambia el nombre de un dispositivo del negocio.
pub async fn rename_device(
    pool: &PgPool,
    device: &AuthenticatedDevice,
    id: DeviceId,
    name: &str,
) -> Result<DeviceBody, ApiError> {
    let mut tx = db::begin(pool).await?;
    if !devices::rename(&mut tx, &device.scope, id, name).await? {
        return Err(not_found());
    }
    let row = devices::find(&mut tx, &device.scope, id).await?.ok_or_else(not_found)?;
    db::commit(tx).await?;
    Ok(to_body(row, device.device_id))
}

/// Revoca otro dispositivo del negocio. El propio se cierra con «Salir».
pub async fn revoke_device(
    pool: &PgPool,
    bus: &EventBus,
    device: &AuthenticatedDevice,
    id: DeviceId,
) -> Result<(), ApiError> {
    if id == device.device_id {
        return Err(ApiError::Conflict {
            message: "Para cerrar la sesión de este dispositivo usa «Salir»".into(),
            details: None,
        });
    }
    let mut tx = db::begin(pool).await?;
    if !devices::revoke(&mut tx, &device.scope, id).await? {
        return Err(not_found());
    }
    let mut pending = PendingEvents::default();
    announce_revoked(&mut tx, &mut pending, &device.scope, &[id]).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(())
}
