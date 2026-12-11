//! Escritura del stock: el **único** lugar con SQL que cambia `products.stock`. Solo lo llama
//! `services::stock::apply_delta`, que además registra el movimiento y el evento.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::scope::{BusinessScope, DeviceId, ProductId};

/// Stock resultante de un cambio aplicado, con el nombre del producto y el umbral de stock bajo del negocio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedStock {
    pub stock: i32,
    pub name: String,
    pub low_stock_threshold: i32,
}

/// Movimiento a registrar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMovement<'a> {
    pub product_id: ProductId,
    pub delta: i32,
    pub stock_after: i32,
    pub reason: &'a str,
    pub note: Option<&'a str>,
    pub invoice_id: Option<Uuid>,
}

/// Movimiento registrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertedMovement {
    pub id: Uuid,
    pub invoice_number: Option<i64>,
    pub device_name: Option<String>,
    pub created_at: OffsetDateTime,
}

/// Suma `delta` al stock solo si el resultado queda entre 0 y 1e9 (bloquea la fila del producto hasta el fin de la
/// transacción). `None` si el producto no es del negocio o el resultado quedaría fuera del rango.
pub async fn add(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    product_id: ProductId,
    delta: i32,
) -> Result<Option<AppliedStock>, sqlx::Error> {
    sqlx::query_as!(
        AppliedStock,
        r#"UPDATE products SET stock = stock + $3::INTEGER, updated_at = now()
           WHERE business_id = $1 AND id = $2 AND stock::BIGINT + $3::INTEGER BETWEEN 0 AND 1000000000
           RETURNING stock, name,
                     (SELECT low_stock_threshold FROM businesses WHERE id = $1) AS "low_stock_threshold!""#,
        scope.business_id() as _,
        product_id as _,
        delta
    )
    .fetch_optional(conn)
    .await
}

/// Inserta el movimiento a nombre del dispositivo del alcance.
pub async fn insert_movement(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    movement: &NewMovement<'_>,
) -> Result<InsertedMovement, sqlx::Error> {
    sqlx::query_as!(
        InsertedMovement,
        r#"WITH inserted AS (
             INSERT INTO stock_movements (business_id, product_id, delta, stock_after, reason, note, invoice_id, device_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id, created_at, device_id)
           SELECT i.id, i.created_at, d.name AS "device_name?",
                  (SELECT v.number FROM invoices v WHERE v.business_id = $1 AND v.id = $7) AS "invoice_number?"
           FROM inserted i LEFT JOIN devices d ON d.business_id = $1 AND d.id = i.device_id"#,
        scope.business_id() as _,
        movement.product_id as _,
        movement.delta,
        movement.stock_after,
        movement.reason,
        movement.note,
        movement.invoice_id,
        scope.device_id() as Option<DeviceId>
    )
    .fetch_one(conn)
    .await
}

/// Fija el stock importado de un respaldo de 1.x (`[{ id, stock }]`). Solo la importación lo usa, sobre productos
/// recién creados en 0; el historial se importa aparte.
pub async fn set_imported(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    rows: &serde_json::Value,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE products p SET stock = r.stock
         FROM jsonb_to_recordset($2) AS r(id UUID, stock INTEGER)
         WHERE p.business_id = $1 AND p.id = r.id",
        scope.business_id() as _,
        rows
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}
