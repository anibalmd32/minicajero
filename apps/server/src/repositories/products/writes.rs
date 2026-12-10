use sqlx::PgConnection;

use super::ProductRecord;
use crate::scope::{BusinessScope, ProductId};

/// Inserta un producto con stock inicial y devuelve su id.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    record: &ProductRecord,
    stock: i32,
) -> Result<ProductId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO products (business_id, code, name, name_key, search_text, price_usd_cents, active, stock)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id AS "id: ProductId""#,
        scope.business_id() as _,
        record.code,
        record.name,
        record.name_key,
        record.search_text,
        record.price_usd_cents,
        record.active,
        stock
    )
    .fetch_one(conn)
    .await
}

/// Reemplaza los datos editables si algo cambió. Devuelve `true` si hubo cambios. No toca el stock.
pub async fn update(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: ProductId,
    record: &ProductRecord,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE products
         SET code = $3, name = $4, name_key = $5, search_text = $6, price_usd_cents = $7, active = $8,
             updated_at = now()
         WHERE business_id = $1 AND id = $2
           AND (code, name, search_text, price_usd_cents, active) IS DISTINCT FROM ($3, $4, $6, $7, $8)",
        scope.business_id() as _,
        id as _,
        record.code,
        record.name,
        record.name_key,
        record.search_text,
        record.price_usd_cents,
        record.active
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Elimina un producto. Devuelve `false` si no existía.
pub async fn delete(conn: &mut PgConnection, scope: &BusinessScope, id: ProductId) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM products WHERE business_id = $1 AND id = $2",
        scope.business_id() as _,
        id as _
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Líneas de factura (de cualquier estado) con el producto.
pub async fn sales_count(conn: &mut PgConnection, scope: &BusinessScope, id: ProductId) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT product_sales_count($1, $2) AS "count!""#,
        scope.business_id() as _,
        id as _
    )
    .fetch_one(conn)
    .await
}
