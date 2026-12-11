//! Lectura del historial de stock: por producto (paginado) y de todo el negocio (filtros y cursor).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::scope::{BusinessScope, DeviceId, ProductId};

/// Movimiento leído con los nombres del producto y del dispositivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementRow {
    pub id: Uuid,
    pub product_id: ProductId,
    pub product_name: String,
    pub delta: i32,
    pub stock_after: i32,
    pub reason: String,
    pub note: Option<String>,
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<i64>,
    pub device_id: Option<DeviceId>,
    pub device_name: Option<String>,
    pub created_at: OffsetDateTime,
}

/// Filtros del historial del negocio. `before` es el cursor: el `id` del último movimiento ya recibido.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovementFilter {
    pub product_id: Option<ProductId>,
    pub reason: Option<String>,
    pub device_id: Option<DeviceId>,
    pub from: Option<OffsetDateTime>,
    pub until: Option<OffsetDateTime>,
    pub before: Option<Uuid>,
}

/// Movimientos de un producto, del más reciente al más antiguo.
pub async fn list_for_product(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    product_id: ProductId,
    page: (i64, i64),
) -> Result<Vec<MovementRow>, sqlx::Error> {
    let filter = MovementFilter {
        product_id: Some(product_id),
        ..MovementFilter::default()
    };
    list(conn, scope, &filter, page).await
}

/// Movimientos de un producto (también decide si el producto se puede borrar).
pub async fn count_for_product(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    product_id: ProductId,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM stock_movements WHERE business_id = $1 AND product_id = $2"#,
        scope.business_id() as _,
        product_id as _
    )
    .fetch_one(conn)
    .await
}

/// Movimientos del negocio que cumplen el filtro, del más reciente al más antiguo.
pub async fn list(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    filter: &MovementFilter,
    page: (i64, i64),
) -> Result<Vec<MovementRow>, sqlx::Error> {
    sqlx::query_as!(
        MovementRow,
        r#"SELECT m.id AS "id!", m.product_id AS "product_id!: ProductId", m.product_name AS "product_name!",
                  m.delta AS "delta!", m.stock_after AS "stock_after!", m.reason AS "reason!", m.note, m.invoice_id,
                  v.number AS "invoice_number?", m.device_id AS "device_id: DeviceId", m.device_name, m.created_at AS "created_at!"
           FROM stock_movement_details m LEFT JOIN invoices v ON v.business_id = m.business_id AND v.id = m.invoice_id
           WHERE m.business_id = $1 AND ($2::UUID IS NULL OR m.product_id = $2) AND ($3::TEXT IS NULL OR m.reason = $3)
             AND ($4::UUID IS NULL OR m.device_id = $4) AND ($5::TIMESTAMPTZ IS NULL OR m.created_at >= $5)
             AND ($6::TIMESTAMPTZ IS NULL OR m.created_at < $6) AND ($7::UUID IS NULL OR (m.created_at, m.id) <
               (SELECT c.created_at, c.id FROM stock_movements c WHERE c.business_id = $1 AND c.id = $7))
           ORDER BY m.created_at DESC, m.id DESC LIMIT $8 OFFSET $9"#,
        scope.business_id() as _,
        filter.product_id as Option<ProductId>,
        filter.reason,
        filter.device_id as Option<DeviceId>,
        filter.from,
        filter.until,
        filter.before,
        page.0,
        page.1
    )
    .fetch_all(conn)
    .await
}
