use sqlx::PgConnection;
use time::OffsetDateTime;

use crate::scope::{BusinessId, BusinessScope};

/// Negocio tal como lo lista la herramienta de administración.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusinessSummary {
    pub id: BusinessId,
    pub name: String,
    pub max_devices: i32,
    pub active_devices: i64,
    pub created_at: OffsetDateTime,
}

/// Crea un negocio. Es la única función de negocio sin alcance: el negocio aún no existe.
pub async fn insert(conn: &mut PgConnection, name: &str, max_devices: i32) -> Result<BusinessId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO businesses (name, max_devices) VALUES ($1, $2) RETURNING id AS "id: BusinessId""#,
        name,
        max_devices
    )
    .fetch_one(conn)
    .await
}

/// Nombre y cupo de dispositivos del negocio.
pub struct BusinessIdentity {
    pub name: String,
    pub max_devices: i32,
}

/// Nombre y cupo de dispositivos del negocio.
pub async fn find_identity(
    conn: &mut PgConnection,
    scope: &BusinessScope,
) -> Result<Option<BusinessIdentity>, sqlx::Error> {
    sqlx::query_as!(
        BusinessIdentity,
        "SELECT name, max_devices FROM businesses WHERE id = $1",
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await
}

/// Bloquea la fila del negocio hasta el fin de la transacción y devuelve su cupo de dispositivos. Serializa las
/// altas de dispositivos del mismo negocio. Usa `FOR NO KEY UPDATE`: `FOR UPDATE` haría esperar a toda inserción
/// en una tabla hija (su clave foránea toma `FOR KEY SHARE`) y se interbloquearía con quien ya tiene el contador.
pub async fn lock_max_devices(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT max_devices FROM businesses WHERE id = $1 FOR NO KEY UPDATE",
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await
}

/// Todos los negocios con sus dispositivos activos (solo `mc-admin`).
pub async fn list_all(conn: &mut PgConnection) -> Result<Vec<BusinessSummary>, sqlx::Error> {
    sqlx::query_as!(
        BusinessSummary,
        r#"SELECT b.id AS "id: BusinessId", b.name, b.max_devices, b.created_at,
                  (SELECT count(*) FROM devices d WHERE d.business_id = b.id AND d.revoked_at IS NULL) AS "active_devices!"
           FROM businesses b ORDER BY b.created_at"#
    )
    .fetch_all(conn)
    .await
}

/// Cambia el cupo de dispositivos. Devuelve `false` si el negocio no existe.
pub async fn set_max_devices(conn: &mut PgConnection, scope: &BusinessScope, max: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE businesses SET max_devices = $2, updated_at = now() WHERE id = $1",
        scope.business_id() as _,
        max
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}
