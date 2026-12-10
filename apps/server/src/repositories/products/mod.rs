//! Productos del negocio. El código se guarda en mayúsculas y es único por negocio (`products_code_key`).
//! El stock no se escribe aquí: lo escribe solo el módulo de stock.

mod search;
mod writes;

use sqlx::PgConnection;
use time::OffsetDateTime;

pub use search::{ProductFilter, count, list};
pub use writes::{delete, insert, sales_count, update};

use crate::scope::{BusinessScope, ProductId};

/// Datos editables de un producto con sus claves de búsqueda y orden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductRecord {
    pub code: Option<String>,
    pub name: String,
    pub name_key: String,
    pub search_text: String,
    pub price_usd_cents: i64,
    pub active: bool,
}

/// Producto leído.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductRow {
    pub id: ProductId,
    pub code: Option<String>,
    pub name: String,
    pub price_usd_cents: i64,
    pub stock: i32,
    pub active: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Producto por id.
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: ProductId,
) -> Result<Option<ProductRow>, sqlx::Error> {
    sqlx::query_as!(
        ProductRow,
        r#"SELECT id AS "id: ProductId", code, name, price_usd_cents, stock, active, created_at, updated_at
           FROM products WHERE business_id = $1 AND id = $2"#,
        scope.business_id() as _,
        id as _
    )
    .fetch_optional(conn)
    .await
}

/// Id del producto con ese código (ya normalizado en mayúsculas), activo o no.
pub async fn find_id_by_code(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    code: &str,
) -> Result<Option<ProductId>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT id AS "id: ProductId" FROM products
           WHERE business_id = $1 AND code IS NOT NULL AND upper(code) = upper($2)"#,
        scope.business_id() as _,
        code
    )
    .fetch_optional(conn)
    .await
}

/// Productos del negocio con esos ids (los que no existen en el negocio se omiten).
pub async fn find_many(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    ids: &[uuid::Uuid],
) -> Result<Vec<ProductRow>, sqlx::Error> {
    sqlx::query_as!(
        ProductRow,
        r#"SELECT id AS "id: ProductId", code, name, price_usd_cents, stock, active, created_at, updated_at
           FROM products WHERE business_id = $1 AND id = ANY($2)"#,
        scope.business_id() as _,
        ids
    )
    .fetch_all(conn)
    .await
}
