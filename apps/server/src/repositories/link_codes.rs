use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::scope::{BusinessId, BusinessScope, DeviceId};

/// Código reclamado para un vínculo.
#[derive(Debug, Clone)]
pub struct ClaimedCode {
    pub id: Uuid,
    pub business_id: BusinessId,
}

/// Estado de un código que no se pudo reclamar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeState {
    Expired,
    Unusable,
}

/// Anula el código abierto del dispositivo (si lo hay) y crea uno nuevo.
pub async fn replace_open(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    device_id: DeviceId,
    code_hash: &[u8],
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM link_codes WHERE business_id = $1 AND created_by_device_id = $2 AND used_at IS NULL",
        scope.business_id() as _,
        device_id as _
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO link_codes (business_id, created_by_device_id, code_hash, expires_at) VALUES ($1, $2, $3, $4)",
        scope.business_id() as _,
        device_id as _,
        code_hash,
        expires_at
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Marca como usado un código vigente cuyo creador sigue activo. Búsqueda global por hash.
/// El `UPDATE` bloquea la fila: un segundo canje simultáneo no encuentra nada.
pub async fn claim(conn: &mut PgConnection, code_hash: &[u8]) -> Result<Option<ClaimedCode>, sqlx::Error> {
    sqlx::query_as!(
        ClaimedCode,
        r#"UPDATE link_codes c SET used_at = now()
           WHERE c.code_hash = $1 AND c.used_at IS NULL AND c.expires_at > now()
             AND EXISTS (SELECT 1 FROM devices d WHERE d.id = c.created_by_device_id AND d.revoked_at IS NULL)
           RETURNING c.id, c.business_id AS "business_id: BusinessId""#,
        code_hash
    )
    .fetch_optional(conn)
    .await
}

/// Por qué no se pudo reclamar un código (global por hash). `None` si no existe.
pub async fn unclaimable_state(conn: &mut PgConnection, code_hash: &[u8]) -> Result<Option<CodeState>, sqlx::Error> {
    let expired = sqlx::query_scalar!(
        r#"SELECT (used_at IS NULL AND expires_at <= now()) AS "expired!" FROM link_codes WHERE code_hash = $1"#,
        code_hash
    )
    .fetch_optional(conn)
    .await?;
    Ok(expired.map(|expired| {
        if expired {
            CodeState::Expired
        } else {
            CodeState::Unusable
        }
    }))
}

/// Anota el dispositivo que se vinculó con el código.
pub async fn set_used_by(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: Uuid,
    device_id: DeviceId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE link_codes SET used_by_device_id = $3 WHERE business_id = $1 AND id = $2",
        scope.business_id() as _,
        id,
        device_id as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Borra los códigos sin usar del negocio (al cambiar o restablecer la contraseña).
pub async fn delete_open(conn: &mut PgConnection, scope: &BusinessScope) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM link_codes WHERE business_id = $1 AND used_at IS NULL",
        scope.business_id() as _
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}

/// Borra, en todos los negocios, los códigos de vínculo vencidos o usados hace más de un día (tarea periódica).
pub async fn delete_stale(conn: &mut PgConnection) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM link_codes
         WHERE (used_at IS NULL AND expires_at <= now()) OR used_at <= now() - interval '1 day'"
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}
