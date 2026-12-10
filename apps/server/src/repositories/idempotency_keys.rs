use sqlx::PgConnection;
use uuid::Uuid;

use crate::scope::BusinessScope;

/// Respuesta guardada de una petición idempotente.
#[derive(Debug, Clone)]
pub struct StoredRecord {
    pub request_hash: Vec<u8>,
    pub status_code: i16,
    pub response: serde_json::Value,
}

/// Bloqueo consultivo de la transacción para esta clave. `false` si otra petición con la misma clave está en curso.
pub async fn try_lock(conn: &mut PgConnection, scope: &BusinessScope, key: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT pg_try_advisory_xact_lock(hashtextextended($1::UUID::TEXT || ':' || $2::UUID::TEXT, 0)) AS "locked!""#,
        scope.business_id() as _,
        key
    )
    .fetch_one(conn)
    .await
}

/// Respuesta guardada para la clave, si la hay.
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    key: Uuid,
) -> Result<Option<StoredRecord>, sqlx::Error> {
    sqlx::query_as!(
        StoredRecord,
        "SELECT request_hash, status_code, response FROM idempotency_keys WHERE business_id = $1 AND key = $2",
        scope.business_id() as _,
        key
    )
    .fetch_optional(conn)
    .await
}

/// Guarda la respuesta en la transacción de la operación.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    key: Uuid,
    record: &StoredRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO idempotency_keys (business_id, key, request_hash, status_code, response) VALUES ($1, $2, $3, $4, $5)",
        scope.business_id() as _,
        key,
        record.request_hash,
        record.status_code,
        record.response
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Borra, en todos los negocios, las respuestas con más de 48 horas (tarea periódica).
pub async fn delete_expired(conn: &mut PgConnection) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!("DELETE FROM idempotency_keys WHERE created_at < now() - interval '48 hours'")
        .execute(conn)
        .await?;
    Ok(result.rows_affected())
}
