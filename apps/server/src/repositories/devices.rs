use sqlx::PgConnection;
use time::OffsetDateTime;

use crate::models::{DeviceOrigin, Platform};
use crate::scope::{BusinessId, BusinessScope, DeviceId, UserId};

/// Datos de un dispositivo nuevo. `token_hash` es el SHA-256 del token: el token nunca llega a la base.
pub struct NewDevice<'a> {
    pub user_id: Option<UserId>,
    pub name: &'a str,
    pub platform: Platform,
    pub origin: DeviceOrigin,
    pub token_hash: &'a [u8],
}

/// Dispositivo encontrado por el hash de su token.
#[derive(Debug, Clone)]
pub struct DeviceSessionRow {
    pub id: DeviceId,
    pub business_id: BusinessId,
    pub user_id: Option<UserId>,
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

/// Dispositivos no revocados del negocio.
pub async fn count_active(conn: &mut PgConnection, scope: &BusinessScope) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM devices WHERE business_id = $1 AND revoked_at IS NULL"#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Dispositivo por el hash de su token. Es global: el negocio se conoce justo por este dato.
pub async fn find_by_token_hash(
    conn: &mut PgConnection,
    token_hash: &[u8],
) -> Result<Option<DeviceSessionRow>, sqlx::Error> {
    sqlx::query_as!(
        DeviceSessionRow,
        r#"SELECT id AS "id: DeviceId", business_id AS "business_id: BusinessId", user_id AS "user_id: UserId",
                  last_seen_at, revoked_at
           FROM devices WHERE token_hash = $1"#,
        token_hash
    )
    .fetch_optional(conn)
    .await
}

/// Dispositivo del negocio tal como lo ve su dueño.
#[derive(Debug, Clone)]
pub struct DeviceRow {
    pub id: DeviceId,
    pub user_id: Option<UserId>,
    pub name: String,
    pub platform: String,
    pub last_seen_at: OffsetDateTime,
    pub revoked_at: Option<OffsetDateTime>,
}

/// Dispositivo del negocio por id (también si está revocado).
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: DeviceId,
) -> Result<Option<DeviceRow>, sqlx::Error> {
    sqlx::query_as!(
        DeviceRow,
        r#"SELECT id AS "id: DeviceId", user_id AS "user_id: UserId", name, platform, last_seen_at, revoked_at
           FROM devices WHERE business_id = $1 AND id = $2"#,
        scope.business_id() as _,
        id as _
    )
    .fetch_optional(conn)
    .await
}
