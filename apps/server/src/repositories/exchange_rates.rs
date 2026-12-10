//! Tasas oficiales (globales, de la API) y estado de la sincronización. No son datos de un negocio.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// Tasa registrada; `rate_scaled` es la tasa × 10⁴.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRate {
    pub id: Uuid,
    pub rate_scaled: i64,
    pub api_date: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub last_checked_at: OffsetDateTime,
}

/// Estado guardado de la sincronización.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncStatusRow {
    pub last_attempt_at: Option<OffsetDateTime>,
    pub last_success_at: Option<OffsetDateTime>,
    pub last_error: Option<String>,
}

const SYNC_LOCK_KEY: i64 = 0x4d43_5241_5445;

/// Bloqueo consultivo de la transacción: con varias instancias, solo una sincroniza a la vez.
pub async fn try_lock_sync(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(r#"SELECT pg_try_advisory_xact_lock($1) AS "locked!""#, SYNC_LOCK_KEY)
        .fetch_one(conn)
        .await
}

/// Última tasa oficial.
pub async fn latest(conn: &mut PgConnection) -> Result<Option<StoredRate>, sqlx::Error> {
    sqlx::query_as!(
        StoredRate,
        r#"SELECT id, (rate * 10000)::BIGINT AS "rate_scaled!", api_date AS "api_date?", created_at, last_checked_at
           FROM exchange_rates ORDER BY created_at DESC, id DESC LIMIT 1"#
    )
    .fetch_optional(conn)
    .await
}

/// Registra una tasa oficial nueva.
pub async fn insert(conn: &mut PgConnection, rate_scaled: i64, api_date: OffsetDateTime) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO exchange_rates (rate, api_date) VALUES ($1::BIGINT / 10000.0, $2)",
        rate_scaled,
        api_date
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// La API devolvió la misma tasa: solo anota la comprobación.
pub async fn touch(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("UPDATE exchange_rates SET last_checked_at = now() WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Estado de la sincronización.
pub async fn sync_status(conn: &mut PgConnection) -> Result<SyncStatusRow, sqlx::Error> {
    let row = sqlx::query_as!(
        SyncStatusRow,
        "SELECT last_attempt_at, last_success_at, last_error FROM rate_sync_status WHERE id"
    )
    .fetch_optional(conn)
    .await?;
    Ok(row.unwrap_or_default())
}

/// Anota un intento: correcto (`error` nulo, también marca el éxito) o fallido (conserva el último éxito).
pub async fn record_attempt(
    conn: &mut PgConnection,
    attempt_at: OffsetDateTime,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE rate_sync_status
         SET last_attempt_at = $1, last_error = $2,
             last_success_at = CASE WHEN $2::TEXT IS NULL THEN now() ELSE last_success_at END
         WHERE id",
        attempt_at,
        error
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Última tasa oficial que ya se avisó a los negocios en `auto`.
pub async fn announced_rate_id(conn: &mut PgConnection) -> Result<Option<Uuid>, sqlx::Error> {
    let id = sqlx::query_scalar!("SELECT announced_rate_id FROM rate_sync_status WHERE id")
        .fetch_optional(conn)
        .await?;
    Ok(id.flatten())
}

/// Anota que la tasa ya se avisó a todos los negocios en `auto`.
pub async fn set_announced(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("UPDATE rate_sync_status SET announced_rate_id = $1 WHERE id", id)
        .execute(conn)
        .await?;
    Ok(())
}
