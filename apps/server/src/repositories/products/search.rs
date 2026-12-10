use sqlx::PgConnection;

use super::ProductRow;
use crate::scope::{BusinessScope, ProductId};

/// Criterios del listado: todas las palabras (patrones `LIKE` escapados) deben aparecer en `search_text`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProductFilter {
    pub patterns: Vec<String>,
    /// Un producto con este código exacto va primero.
    pub exact_code: Option<String>,
    pub active: Option<bool>,
    /// Solo productos con stock menor o igual.
    pub max_stock: Option<i32>,
}

/// Página de productos: primero el de código exacto y luego por nombre.
pub async fn list(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    filter: &ProductFilter,
    page: (i64, i64),
) -> Result<Vec<ProductRow>, sqlx::Error> {
    sqlx::query_as!(
        ProductRow,
        r#"SELECT p.id AS "id: ProductId", p.code, p.name, p.price_usd_cents, p.stock, p.active, p.created_at,
                  p.updated_at
           FROM products p
           WHERE p.business_id = $1
             AND NOT EXISTS (SELECT 1 FROM unnest($2::TEXT[]) AS t(pattern) WHERE NOT p.search_text LIKE t.pattern)
             AND ($3::BOOLEAN IS NULL OR p.active = $3) AND ($4::INTEGER IS NULL OR p.stock <= $4)
           ORDER BY CASE WHEN p.code = $5 THEN 0 ELSE 1 END, p.name_key COLLATE "C", p.id
           LIMIT $6 OFFSET $7"#,
        scope.business_id() as _,
        &filter.patterns,
        filter.active,
        filter.max_stock,
        filter.exact_code,
        page.0,
        page.1
    )
    .fetch_all(conn)
    .await
}

/// Total de productos que cumplen el filtro.
pub async fn count(conn: &mut PgConnection, scope: &BusinessScope, filter: &ProductFilter) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM products p
           WHERE p.business_id = $1
             AND NOT EXISTS (SELECT 1 FROM unnest($2::TEXT[]) AS t(pattern) WHERE NOT p.search_text LIKE t.pattern)
             AND ($3::BOOLEAN IS NULL OR p.active = $3) AND ($4::INTEGER IS NULL OR p.stock <= $4)"#,
        scope.business_id() as _,
        &filter.patterns,
        filter.active,
        filter.max_stock
    )
    .fetch_one(conn)
    .await
}
