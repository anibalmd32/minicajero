//! Catálogo de productos: listado con búsqueda y filtros, alta, consulta por id o código, edición y baja.

mod errors;
mod filter;
mod mutations;
mod validation;

use minicajero_domain::product_code::{PRODUCT_CODE_MAX_LENGTH, normalize_product_code};
use minicajero_domain::text::js_trim;
use sqlx::{PgConnection, PgPool};

pub use filter::{ProductFlags, parse_product_filter};
pub use mutations::{create_product, delete_product, update_product};
pub use validation::{ProductData, STOCK_MAX, validate_new_product, validate_product_update};

use crate::dto::cents::Cents;
use crate::dto::products::{ProductBody, ProductPage};
use crate::errors::ApiError;
use crate::repositories::products::{self, ProductRow};
use crate::repositories::settings;
use crate::scope::{BusinessScope, ProductId};
use crate::services::pagination::Pagination;

/// Forma de la API: `low_stock` si el stock no supera el umbral del negocio.
pub fn to_body(row: ProductRow, threshold: i32) -> ProductBody {
    ProductBody {
        low_stock: row.stock <= threshold,
        id: row.id,
        code: row.code,
        name: row.name,
        price_usd_cents: Cents(row.price_usd_cents),
        stock: row.stock,
        active: row.active,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn not_found() -> ApiError {
    ApiError::NotFound("Producto no encontrado".into())
}

/// Producto del negocio; 404 si no existe en este negocio.
pub async fn find_product(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: ProductId,
) -> Result<ProductRow, ApiError> {
    products::find(conn, scope, id).await?.ok_or_else(not_found)
}

/// Producto del negocio en la forma de la API.
pub async fn load_product(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: ProductId,
) -> Result<ProductBody, ApiError> {
    let row = find_product(conn, scope, id).await?;
    Ok(to_body(row, settings::low_stock_threshold(conn, scope).await?))
}

/// `GET /products/:id`.
pub async fn get_product(pool: &PgPool, scope: &BusinessScope, id: ProductId) -> Result<ProductBody, ApiError> {
    load_product(&mut *pool.acquire().await?, scope, id).await
}

/// `GET /products/by-code`: código exacto sin distinguir mayúsculas, también inactivos; 404 si no hay.
pub async fn get_product_by_code(pool: &PgPool, scope: &BusinessScope, raw: &str) -> Result<ProductBody, ApiError> {
    let mut conn = pool.acquire().await?;
    let id = match normalize_product_code(raw) {
        Some(code) => products::find_id_by_code(&mut conn, scope, &code).await?,
        None => None,
    };
    let Some(id) = id else {
        let shown: String = js_trim(raw).chars().take(PRODUCT_CODE_MAX_LENGTH).collect();
        return Err(ApiError::NotFound(format!(
            "No hay ningún producto con el código {shown}"
        )));
    };
    load_product(&mut conn, scope, id).await
}

/// Página de productos filtrada por búsqueda, estado y stock.
pub async fn search_products(
    pool: &PgPool,
    scope: &BusinessScope,
    q: Option<&str>,
    flags: ProductFlags,
    page: Pagination,
) -> Result<ProductPage, ApiError> {
    let mut conn = pool.acquire().await?;
    let threshold = settings::low_stock_threshold(&mut conn, scope).await?;
    let filter = parse_product_filter(q, flags, threshold)?;
    let rows = products::list(&mut conn, scope, &filter, (page.limit, page.offset)).await?;
    Ok(ProductPage {
        items: rows.into_iter().map(|row| to_body(row, threshold)).collect(),
        total: products::count(&mut conn, scope, &filter).await?,
        limit: page.limit,
        offset: page.offset,
        low_stock_threshold: threshold,
    })
}
