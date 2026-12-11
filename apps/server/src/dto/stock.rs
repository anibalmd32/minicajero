use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use ts_rs::TS;
use uuid::Uuid;

use crate::models::StockReason;
use crate::scope::{DeviceId, ProductId};

/// Movimiento de stock con el producto y el dispositivo que lo originó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StockMovementBody {
    #[ts(type = "string")]
    pub id: Uuid,
    pub product_id: ProductId,
    pub product_name: String,
    pub delta: i32,
    pub stock_after: i32,
    pub reason: StockReason,
    pub note: Option<String>,
    #[ts(type = "string | null")]
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<i64>,
    pub device_id: Option<DeviceId>,
    pub device_name: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
}

/// Historial de un producto (`GET /products/:id/stock-movements`), del más reciente al más antiguo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StockMovementPage {
    pub items: Vec<StockMovementBody>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

/// Movimientos del negocio (`GET /stock-movements`) con paginación por cursor: `next_cursor` es el `id` desde el
/// que pedir la página siguiente, o `null` si no hay más.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StockMovementFeed {
    pub items: Vec<StockMovementBody>,
    #[ts(type = "string | null")]
    pub next_cursor: Option<Uuid>,
}

/// Evento `stock.moved`: el movimiento y el stock resultante del producto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StockMovedPayload {
    #[ts(type = "string")]
    pub movement_id: Uuid,
    pub product_id: ProductId,
    pub product_name: String,
    pub delta: i32,
    pub stock_after: i32,
    pub reason: StockReason,
    pub note: Option<String>,
    #[ts(type = "string | null")]
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<i64>,
    pub device_id: Option<DeviceId>,
    pub device_name: Option<String>,
    pub low_stock: bool,
}
