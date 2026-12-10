use sqlx::PgConnection;

use crate::scope::{BusinessId, BusinessScope, DeviceId};

/// Revoca un dispositivo activo del negocio. `false` si no existe o ya estaba revocado.
pub async fn revoke(conn: &mut PgConnection, scope: &BusinessScope, id: DeviceId) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE devices SET revoked_at = now() WHERE business_id = $1 AND id = $2 AND revoked_at IS NULL",
        scope.business_id() as _,
        id as _
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Negocio de un dispositivo. Es global: solo para `mc-admin`, que recibe el id del dispositivo.
pub async fn find_business(conn: &mut PgConnection, id: DeviceId) -> Result<Option<BusinessId>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT business_id AS "business_id: BusinessId" FROM devices WHERE id = $1"#,
        id as _
    )
    .fetch_optional(conn)
    .await
}

/// Revoca todos los dispositivos activos del negocio salvo `keep` (ninguno se salva con `None`). Devuelve los
/// revocados. Quien robó la contraseña pudo vincular otro dispositivo con código: por eso caen todos.
pub async fn revoke_all_except(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    keep: Option<DeviceId>,
) -> Result<Vec<DeviceId>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"UPDATE devices SET revoked_at = now()
           WHERE business_id = $1 AND ($2::uuid IS NULL OR id <> $2) AND revoked_at IS NULL
           RETURNING id AS "id: DeviceId""#,
        scope.business_id() as _,
        keep as _
    )
    .fetch_all(conn)
    .await
}

/// Revoca, en todos los negocios, los dispositivos sin uso en 90 días (tarea periódica).
/// No se borran: su nombre sigue en el historial de movimientos.
pub async fn revoke_stale(conn: &mut PgConnection) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE devices SET revoked_at = now()
         WHERE revoked_at IS NULL AND last_seen_at <= now() - interval '90 days'"
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}
