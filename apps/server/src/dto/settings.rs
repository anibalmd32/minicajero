use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::numbers::PercentValue;
use crate::models::DisplayCurrency;

/// Configuración del negocio (`GET` y `PUT /settings`), con los mismos campos que 1.x.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsBody {
    pub business_name: String,
    /// RIF normalizado (`J-12345678-9`) o `""`.
    pub business_rif: String,
    pub business_address: String,
    pub business_phone: String,
    /// IVA en porcentaje, de 0 a 100 con 2 decimales.
    pub iva_percent: PercentValue,
    pub display_currency: DisplayCurrency,
    /// Un producto con esta cantidad o menos tiene stock bajo.
    pub low_stock_threshold: i32,
}

/// Evento `settings.changed`: los campos que cambiaron y la configuración resultante.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsChangedPayload {
    pub changed: Vec<String>,
    pub settings: SettingsBody,
}
