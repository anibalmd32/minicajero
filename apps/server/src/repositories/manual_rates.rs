//! Tasas manuales y modo de tasa de cada negocio, e historial combinado con las oficiales.

use sqlx::PgConnection;

use super::exchange_rates::StoredRate;
use crate::scope::{BusinessId, BusinessScope};

/// Registro del historial: oficial o manual del negocio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub id: uuid::Uuid,
    pub rate_scaled: i64,
    pub api_date: Option<time::OffsetDateTime>,
    pub created_at: time::OffsetDateTime,
    pub last_checked_at: time::OffsetDateTime,
    pub manual: bool,
}

/// Última tasa manual del negocio.
pub async fn latest(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Option<StoredRate>, sqlx::Error> {
    sqlx::query_as!(
        StoredRate,
        r#"SELECT id, (rate * 10000)::BIGINT AS "rate_scaled!", NULL::TIMESTAMPTZ AS "api_date?", created_at,
                  created_at AS last_checked_at
           FROM manual_rates WHERE business_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1"#,
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await
}

/// Registra una tasa manual a nombre del dispositivo del alcance.
pub async fn insert(conn: &mut PgConnection, scope: &BusinessScope, rate_scaled: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO manual_rates (business_id, rate, device_id) VALUES ($1, $2::BIGINT / 10000.0, $3)",
        scope.business_id() as _,
        rate_scaled,
        scope.device_id() as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Modo de tasa del negocio.
pub async fn mode(conn: &mut PgConnection, scope: &BusinessScope) -> Result<String, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT rate_mode FROM businesses WHERE id = $1",
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Cambia el modo de tasa. Devuelve `true` si cambió.
pub async fn set_mode(conn: &mut PgConnection, scope: &BusinessScope, mode: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE businesses SET rate_mode = $2, updated_at = now() WHERE id = $1 AND rate_mode <> $2",
        scope.business_id() as _,
        mode
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Negocios en modo `auto`, de todos los negocios: lo usa la sincronización global.
pub async fn auto_businesses(conn: &mut PgConnection) -> Result<Vec<BusinessId>, sqlx::Error> {
    sqlx::query_scalar!(r#"SELECT id AS "id: BusinessId" FROM businesses WHERE rate_mode = 'auto' ORDER BY id"#)
        .fetch_all(conn)
        .await
}

/// Página del historial del negocio: tasas oficiales y sus manuales, de la más reciente a la más antigua.
pub async fn history(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    limit: i64,
    offset: i64,
) -> Result<Vec<HistoryRow>, sqlx::Error> {
    sqlx::query_as!(
        HistoryRow,
        r#"SELECT id AS "id!", rate_scaled AS "rate_scaled!", api_date, created_at AS "created_at!",
                  last_checked_at AS "last_checked_at!", manual AS "manual!"
           FROM (SELECT id, (rate * 10000)::BIGINT AS rate_scaled, api_date, created_at, last_checked_at,
                        false AS manual FROM exchange_rates
                 UNION ALL
                 SELECT id, (rate * 10000)::BIGINT, NULL, created_at, created_at, true
                 FROM manual_rates WHERE business_id = $1) AS rates
           ORDER BY created_at DESC, id DESC LIMIT $2 OFFSET $3"#,
        scope.business_id() as _,
        limit,
        offset
    )
    .fetch_all(conn)
    .await
}

/// Total del historial del negocio.
pub async fn history_total(conn: &mut PgConnection, scope: &BusinessScope) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT (SELECT count(*) FROM exchange_rates) + (SELECT count(*) FROM manual_rates WHERE business_id = $1)
           AS "total!""#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}
