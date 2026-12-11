//! Historial de stock: por producto (paginado como 1.x) y de todo el negocio (filtros y cursor).

use minicajero_domain::dates::{local_day_end_utc, local_day_start_utc, parse_local_date};
use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::stock::{StockMovementBody, StockMovementFeed, StockMovementPage};
use crate::errors::{ApiError, ErrorDetails};
use crate::models::StockReason;
use crate::repositories::stock_movements::{self, MovementFilter, MovementRow};
use crate::scope::{BusinessScope, DeviceId, ProductId};
use crate::services::pagination::{Pagination, parse_pagination};
use crate::services::products::find_product;

/// Filtros crudos de `GET /stock-movements`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MovementQuery<'a> {
    pub product_id: Option<&'a str>,
    pub reason: Option<&'a str>,
    pub device_id: Option<&'a str>,
    pub from: Option<&'a str>,
    pub to: Option<&'a str>,
    pub cursor: Option<&'a str>,
    pub limit: Option<&'a str>,
}

fn to_body(row: MovementRow) -> StockMovementBody {
    StockMovementBody {
        reason: StockReason::parse(&row.reason).unwrap_or(StockReason::Adjustment),
        id: row.id,
        product_id: row.product_id,
        product_name: row.product_name,
        delta: row.delta,
        stock_after: row.stock_after,
        note: row.note,
        invoice_id: row.invoice_id,
        invoice_number: row.invoice_number,
        device_id: row.device_id,
        device_name: row.device_name,
        created_at: row.created_at,
    }
}

/// Movimientos de un producto, del más reciente al más antiguo; 404 si no es del negocio.
pub async fn product_movements(
    pool: &PgPool,
    scope: &BusinessScope,
    id: ProductId,
    page: Pagination,
) -> Result<StockMovementPage, ApiError> {
    let mut conn = pool.acquire().await?;
    find_product(&mut conn, scope, id).await?;
    let rows = stock_movements::list_for_product(&mut conn, scope, id, (page.limit, page.offset)).await?;
    Ok(StockMovementPage {
        items: rows.into_iter().map(to_body).collect(),
        total: stock_movements::count_for_product(&mut conn, scope, id).await?,
        limit: page.limit,
        offset: page.offset,
    })
}

fn read<T>(details: &mut ErrorDetails, field: &str, raw: Option<&str>, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
    let raw = raw.map(str::trim).filter(|raw| !raw.is_empty())?;
    let parsed = parse(raw);
    if parsed.is_none() {
        let message = match field {
            "reason" => format!("Valor no permitido. Opciones: {}", StockReason::ALL.join(", ")),
            "from" | "to" => "Debe ser una fecha AAAA-MM-DD".to_owned(),
            _ => "Identificador inválido".to_owned(),
        };
        details.insert(field.to_owned(), message);
    }
    parsed
}

fn parse_filter(query: &MovementQuery<'_>) -> Result<MovementFilter, ApiError> {
    let mut details = ErrorDetails::new();
    let uuid = |raw: &str| Uuid::parse_str(raw).ok();
    let filter = MovementFilter {
        product_id: read(&mut details, "product_id", query.product_id, uuid).map(ProductId),
        reason: read(&mut details, "reason", query.reason, StockReason::parse).map(|r| r.as_str().to_owned()),
        device_id: read(&mut details, "device_id", query.device_id, uuid).map(DeviceId),
        from: read(&mut details, "from", query.from, parse_local_date).map(local_day_start_utc),
        until: read(&mut details, "to", query.to, parse_local_date).map(local_day_end_utc),
        before: read(&mut details, "cursor", query.cursor, uuid),
    };
    if details.is_empty() {
        return Ok(filter);
    }
    Err(ApiError::BadRequest {
        message: "Parámetros de búsqueda inválidos".into(),
        details: Some(details),
    })
}

/// Movimientos del negocio filtrados por producto, motivo, dispositivo y días locales (`from` y `to` incluidos),
/// con paginación por cursor.
pub async fn business_movements(
    pool: &PgPool,
    scope: &BusinessScope,
    query: &MovementQuery<'_>,
) -> Result<StockMovementFeed, ApiError> {
    let filter = parse_filter(query)?;
    let limit = parse_pagination(query.limit, None)?.limit;
    let rows = stock_movements::list(&mut *pool.acquire().await?, scope, &filter, (limit, 0)).await?;
    let full_page = i64::try_from(rows.len()).is_ok_and(|count| count == limit);
    let next_cursor = rows.last().filter(|_| full_page).map(|row| row.id);
    Ok(StockMovementFeed {
        items: rows.into_iter().map(to_body).collect(),
        next_cursor,
    })
}
