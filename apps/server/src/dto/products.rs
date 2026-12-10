use serde::Serialize;
use time::OffsetDateTime;
use ts_rs::TS;

use super::cents::Cents;
use crate::scope::ProductId;

/// Producto con su precio en centavos de USD y la marca de stock bajo según el umbral del negocio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ProductBody {
    pub id: ProductId,
    pub code: Option<String>,
    pub name: String,
    pub price_usd_cents: Cents,
    pub stock: i32,
    pub active: bool,
    pub low_stock: bool,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub updated_at: OffsetDateTime,
}

/// Página del listado de productos, con el umbral de stock bajo aplicado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ProductPage {
    pub items: Vec<ProductBody>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub low_stock_threshold: i32,
}
