use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::scope::BusinessId;

/// Clave nueva: solo su hash.
pub struct NewActivationKey<'a> {
    pub key_hash: &'a [u8],
    pub email: Option<&'a str>,
    pub max_devices: i32,
    pub expires_at: Option<OffsetDateTime>,
}

/// Clave reclamada para una activación.
#[derive(Debug, Clone)]
pub struct ClaimedKey {
    pub id: Uuid,
    pub email: Option<String>,
    pub max_devices: i32,
}

/// Clave tal como la lista `mc-admin` (nunca el texto de la clave: no se guarda).
#[derive(Debug, Clone)]
pub struct ActivationKeyRow {
    pub id: Uuid,
    pub email: Option<String>,
    pub max_devices: i32,
    pub created_at: OffsetDateTime,
    pub expires_at: Option<OffsetDateTime>,
    pub used_at: Option<OffsetDateTime>,
    pub revoked_at: Option<OffsetDateTime>,
    pub business_id: Option<BusinessId>,
}

pub async fn insert(conn: &mut PgConnection, key: &NewActivationKey<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar!(
        "INSERT INTO activation_keys (key_hash, email, max_devices, expires_at) VALUES ($1, $2, $3, $4) RETURNING id",
        key.key_hash,
        key.email,
        key.max_devices,
        key.expires_at
    )
    .fetch_one(conn)
    .await
}

/// Marca como usada una clave vigente (sin usar, sin revocar, sin vencer). Búsqueda global por hash.
/// El `UPDATE` bloquea la fila: un segundo canje simultáneo espera, vuelve a evaluar el `WHERE` y no encuentra nada.
pub async fn claim(conn: &mut PgConnection, key_hash: &[u8]) -> Result<Option<ClaimedKey>, sqlx::Error> {
    sqlx::query_as!(
        ClaimedKey,
        "UPDATE activation_keys SET used_at = now()
         WHERE key_hash = $1 AND used_at IS NULL AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at > now())
         RETURNING id, email, max_devices",
        key_hash
    )
    .fetch_optional(conn)
    .await
}

/// Anota el negocio que creó la clave.
pub async fn attach_business(conn: &mut PgConnection, id: Uuid, business_id: BusinessId) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE activation_keys SET business_id = $2 WHERE id = $1",
        id,
        business_id as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Todas las claves, de la más nueva a la más vieja (solo `mc-admin`).
pub async fn list_all(conn: &mut PgConnection) -> Result<Vec<ActivationKeyRow>, sqlx::Error> {
    sqlx::query_as!(
        ActivationKeyRow,
        r#"SELECT id, email, max_devices, created_at, expires_at, used_at, revoked_at,
                  business_id AS "business_id: BusinessId"
           FROM activation_keys ORDER BY created_at DESC"#
    )
    .fetch_all(conn)
    .await
}

/// Revoca una clave sin usar. Devuelve `false` si no existe o ya se usó o revocó.
pub async fn revoke(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE activation_keys SET revoked_at = now() WHERE id = $1 AND used_at IS NULL AND revoked_at IS NULL",
        id
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// ¿Hay una clave vigente con ese hash? Búsqueda global; no bloquea (la reclama `claim`).
pub async fn is_claimable(conn: &mut PgConnection, key_hash: &[u8]) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT 1 FROM activation_keys
             WHERE key_hash = $1 AND used_at IS NULL AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at > now())
           ) AS "exists!""#,
        key_hash
    )
    .fetch_one(conn)
    .await
}
