//! Administración de negocios (`mc-admin businesses`).

use sqlx::PgPool;

use crate::db;
use crate::errors::ApiError;
use crate::repositories::businesses::{self, BusinessSummary};
use crate::scope::{BusinessId, BusinessScope};
use crate::services::activation::keys::MAX_DEVICES_RANGE;

/// Todos los negocios con sus dispositivos activos.
pub async fn list_businesses(pool: &PgPool) -> Result<Vec<BusinessSummary>, ApiError> {
    let mut conn = pool.acquire().await?;
    Ok(businesses::list_all(&mut conn).await?)
}

/// Cambia el cupo de dispositivos. No revoca los que sobren: el negocio no podrá vincular más hasta liberar cupo.
pub async fn set_max_devices(pool: &PgPool, id: BusinessId, max: i32) -> Result<bool, ApiError> {
    if !MAX_DEVICES_RANGE.contains(&max) {
        return Err(ApiError::BadRequest {
            message: "El cupo debe estar entre 1 y 100".into(),
            details: None,
        });
    }
    let mut tx = db::begin(pool).await?;
    let updated = businesses::set_max_devices(&mut tx, &BusinessScope::system(id), max).await?;
    db::commit(tx).await?;
    Ok(updated)
}
