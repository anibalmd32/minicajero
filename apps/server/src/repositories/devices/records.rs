use sqlx::PgConnection;
use time::OffsetDateTime;

use crate::models::{DeviceOrigin, Platform};
use crate::scope::{BusinessScope, DeviceId, UserId};

/// Datos de un dispositivo nuevo. `token_hash` es el SHA-256 del token: el token nunca llega a la base.
pub struct NewDevice<'a> {
    pub user_id: Option<UserId>,
    pub name: &'a str,
    pub platform: Platform,
    pub origin: DeviceOrigin,
    pub token_hash: &'a [u8],
}

/// Dispositivo del negocio tal como lo ve su dueño.
#[derive(Debug, Clone)]
pub struct DeviceRow {
    pub id: DeviceId,
    pub user_id: Option<UserId>,
    pub name: String,
    pub platform: String,
    pub created_at: OffsetDateTime,
    pub last_seen_at: OffsetDateTime,
    pub revoked_at: Option<OffsetDateTime>,
}

/// Da de alta un dispositivo del negocio.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    device: &NewDevice<'_>,
) -> Result<DeviceId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO devices (business_id, user_id, name, platform, origin, token_hash)
           VALUES ($1, $2, $3, $4, $5, $6) RETURNING id AS "id: DeviceId""#,
        scope.business_id() as _,
        device.user_id as _,
        device.name,
        device.platform.as_str(),
        device.origin.as_str(),
        device.token_hash
    )
    .fetch_one(conn)
    .await
}

/// Dispositivo del negocio por id (también si está revocado).
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: DeviceId,
) -> Result<Option<DeviceRow>, sqlx::Error> {
    sqlx::query_as!(
        DeviceRow,
        r#"SELECT id AS "id: DeviceId", user_id AS "user_id: UserId", name, platform, created_at, last_seen_at,
                  revoked_at
           FROM devices WHERE business_id = $1 AND id = $2"#,
        scope.business_id() as _,
        id as _
    )
    .fetch_optional(conn)
    .await
}

/// Dispositivos activos del negocio, del más reciente al más antiguo.
pub async fn list_active(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Vec<DeviceRow>, sqlx::Error> {
    sqlx::query_as!(
        DeviceRow,
        r#"SELECT id AS "id: DeviceId", user_id AS "user_id: UserId", name, platform, created_at, last_seen_at,
                  revoked_at
           FROM devices
           WHERE business_id = $1 AND revoked_at IS NULL AND last_seen_at > now() - interval '90 days'
           ORDER BY last_seen_at DESC"#,
        scope.business_id() as _
    )
    .fetch_all(conn)
    .await
}

/// Cambia el nombre de un dispositivo activo. `false` si no existe en el negocio.
pub async fn rename(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: DeviceId,
    name: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE devices SET name = $3 WHERE business_id = $1 AND id = $2 AND revoked_at IS NULL",
        scope.business_id() as _,
        id as _,
        name
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}
