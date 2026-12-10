use sqlx::PgConnection;

use crate::scope::{BusinessId, BusinessScope, DeviceId, UserId};

/// Dispositivo vigente encontrado por el hash de su token.
#[derive(Debug, Clone)]
pub struct DeviceSessionRow {
    pub id: DeviceId,
    pub business_id: BusinessId,
    pub user_id: Option<UserId>,
}

/// Dispositivo vigente (sin revocar y usado en los últimos 90 días) por el hash de su token.
/// Es global: el negocio se conoce justo por este dato.
pub async fn find_active_by_token_hash(
    conn: &mut PgConnection,
    token_hash: &[u8],
) -> Result<Option<DeviceSessionRow>, sqlx::Error> {
    sqlx::query_as!(
        DeviceSessionRow,
        r#"SELECT id AS "id: DeviceId", business_id AS "business_id: BusinessId", user_id AS "user_id: UserId"
           FROM devices
           WHERE token_hash = $1 AND revoked_at IS NULL AND last_seen_at > now() - interval '90 days'"#,
        token_hash
    )
    .fetch_optional(conn)
    .await
}

/// Anota el uso del dispositivo, como mucho una vez por minuto (vencimiento deslizante).
pub async fn touch(conn: &mut PgConnection, scope: &BusinessScope, id: DeviceId) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE devices SET last_seen_at = now()
         WHERE business_id = $1 AND id = $2 AND last_seen_at < now() - interval '1 minute'",
        scope.business_id() as _,
        id as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Dispositivos que ocupan cupo: sin revocar y usados en los últimos 90 días.
pub async fn count_active(conn: &mut PgConnection, scope: &BusinessScope) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM devices
           WHERE business_id = $1 AND revoked_at IS NULL AND last_seen_at > now() - interval '90 days'"#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// ¿Sigue vigente el dispositivo?
pub async fn is_active(conn: &mut PgConnection, scope: &BusinessScope, id: DeviceId) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT 1 FROM devices
             WHERE business_id = $1 AND id = $2 AND revoked_at IS NULL AND last_seen_at > now() - interval '90 days'
           ) AS "active!""#,
        scope.business_id() as _,
        id as _
    )
    .fetch_one(conn)
    .await
}
