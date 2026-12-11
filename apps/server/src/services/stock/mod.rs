//! Stock (ADR-0014): `apply_delta` es el **único** camino que cambia `products.stock`. Cada cambio deja un
//! movimiento y un evento `stock.moved` en la misma transacción, que ya tomó el contador del negocio
//! (`PendingEvents::lock`): dos operaciones sobre los mismos productos nunca se esperan en cruz.

mod adjust;
mod errors;
mod history;

use sqlx::PgConnection;
use uuid::Uuid;

pub use adjust::{StockAdjustment, adjust_stock, parse_adjustment};
pub use errors::{insufficient_stock, stock_max_exceeded};
pub use history::{MovementQuery, business_movements, product_movements};

use crate::dto::stock::StockMovedPayload;
use crate::errors::ApiError;
use crate::events::{Event, PendingEvents};
use crate::models::StockReason;
use crate::repositories::stock::{self, AppliedStock, InsertedMovement, NewMovement};
use crate::scope::{BusinessScope, ProductId};

/// Stock máximo de un producto.
pub const STOCK_MAX: i32 = 1_000_000_000;

/// Cambio de stock pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockDelta {
    pub product_id: ProductId,
    pub delta: i32,
    pub reason: StockReason,
    pub note: Option<String>,
    pub invoice_id: Option<Uuid>,
}

async fn rejection(conn: &mut PgConnection, scope: &BusinessScope, change: &StockDelta) -> Result<ApiError, ApiError> {
    let Some(product) = crate::repositories::products::find(conn, scope, change.product_id).await? else {
        return Ok(ApiError::NotFound("Producto no encontrado".into()));
    };
    match i64::from(product.stock) + i64::from(change.delta) < 0 {
        true => Ok(insufficient_stock(product.stock, change.delta.saturating_neg())),
        false => Ok(stock_max_exceeded()),
    }
}

fn check_delta(delta: i32) -> Result<(), ApiError> {
    if delta == 0 {
        return Err(errors::zero_delta());
    }
    if delta.unsigned_abs() > STOCK_MAX.unsigned_abs() {
        return Err(stock_max_exceeded());
    }
    Ok(())
}

fn new_movement(change: &StockDelta, stock_after: i32) -> NewMovement<'_> {
    NewMovement {
        product_id: change.product_id,
        delta: change.delta,
        stock_after,
        reason: change.reason.as_str(),
        note: change.note.as_deref(),
        invoice_id: change.invoice_id,
    }
}

fn moved_payload(
    scope: &BusinessScope,
    change: &StockDelta,
    applied: AppliedStock,
    inserted: InsertedMovement,
) -> StockMovedPayload {
    StockMovedPayload {
        movement_id: inserted.id,
        product_id: change.product_id,
        product_name: applied.name,
        delta: change.delta,
        stock_after: applied.stock,
        reason: change.reason,
        note: change.note.clone(),
        invoice_id: change.invoice_id,
        invoice_number: inserted.invoice_number,
        device_id: scope.device_id(),
        device_name: inserted.device_name,
        low_stock: applied.stock <= applied.low_stock_threshold,
    }
}

/// Aplica `delta` al stock dentro de la transacción del llamador (que ya llamó a `PendingEvents::lock`), registra
/// el movimiento y el evento. 404 si el producto no es del negocio, 409 si el stock quedaría negativo y 400 si
/// superaría el máximo.
pub async fn apply_delta(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    change: &StockDelta,
) -> Result<StockMovedPayload, ApiError> {
    check_delta(change.delta)?;
    let Some(applied) = stock::add(conn, scope, change.product_id, change.delta).await? else {
        return Err(rejection(conn, scope, change).await?);
    };
    let inserted = stock::insert_movement(conn, scope, &new_movement(change, applied.stock)).await?;
    let payload = moved_payload(scope, change, applied, inserted);
    pending.record(conn, scope, Event::StockMoved(payload.clone())).await?;
    Ok(payload)
}

/// Aplica varios cambios en orden de `product_id` (orden de bloqueos de las filas de datos).
pub async fn apply_deltas(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    mut changes: Vec<StockDelta>,
) -> Result<Vec<StockMovedPayload>, ApiError> {
    changes.sort_by_key(|change| change.product_id);
    let mut applied = Vec::with_capacity(changes.len());
    for change in &changes {
        applied.push(apply_delta(conn, pending, scope, change).await?);
    }
    Ok(applied)
}
/// El stock inicial del alta entra como movimiento `initial` (el único camino que escribe el stock).
pub async fn record_initial_stock(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    product_id: ProductId,
    stock: i32,
) -> Result<(), ApiError> {
    if stock == 0 {
        return Ok(());
    }
    let initial = StockDelta {
        product_id,
        delta: stock,
        reason: StockReason::Initial,
        note: None,
        invoice_id: None,
    };
    apply_delta(conn, pending, scope, &initial).await.map(|_| ())
}
