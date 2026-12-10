use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dto::changes::EntityChangedPayload;
use crate::dto::exchange_rates::RateBody;
use crate::dto::imports::ImportSummary;
use crate::dto::invoices::InvoiceChangedPayload;
use crate::dto::payments::PaymentChangedPayload;
use crate::dto::settings::SettingsChangedPayload;
use crate::dto::stock::StockMovedPayload;
use crate::models::{DeviceOrigin, Platform};
use crate::scope::DeviceId;

/// Dispositivo que se unió al negocio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceLinkedPayload {
    pub id: DeviceId,
    pub name: String,
    pub platform: Platform,
    /// Cómo se unió: con un código de vínculo, al entrar con contraseña o al activar la cuenta.
    pub origin: DeviceOrigin,
}

/// Dispositivo revocado: si es el propio, el servidor cierra su WebSocket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceRevokedPayload {
    pub id: DeviceId,
}

/// Evento del libro de un negocio. Se escribe en la transacción del cambio y se difunde tras el `COMMIT`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "payload")]
#[ts(export)]
pub enum Event {
    #[serde(rename = "device.linked")]
    DeviceLinked(DeviceLinkedPayload),
    #[serde(rename = "device.revoked")]
    DeviceRevoked(DeviceRevokedPayload),
    #[serde(rename = "settings.changed")]
    SettingsChanged(SettingsChangedPayload),
    #[serde(rename = "rate.changed")]
    RateChanged(RateBody),
    #[serde(rename = "customer.changed")]
    CustomerChanged(EntityChangedPayload),
    #[serde(rename = "product.changed")]
    ProductChanged(EntityChangedPayload),
    #[serde(rename = "stock.moved")]
    StockMoved(StockMovedPayload),
    #[serde(rename = "invoice.created")]
    InvoiceCreated(InvoiceChangedPayload),
    #[serde(rename = "invoice.voided")]
    InvoiceVoided(InvoiceChangedPayload),
    #[serde(rename = "payment.created")]
    PaymentCreated(PaymentChangedPayload),
    #[serde(rename = "payment.deleted")]
    PaymentDeleted(PaymentChangedPayload),
    #[serde(rename = "data.imported")]
    DataImported(ImportSummary),
}

impl Event {
    /// Nombre del tipo, igual al de la columna `business_events.type`.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::DeviceLinked(_) => "device.linked",
            Self::DeviceRevoked(_) => "device.revoked",
            Self::SettingsChanged(_) => "settings.changed",
            Self::RateChanged(_) => "rate.changed",
            Self::CustomerChanged(_) => "customer.changed",
            Self::ProductChanged(_) => "product.changed",
            Self::StockMoved(_) => "stock.moved",
            Self::InvoiceCreated(_) => "invoice.created",
            Self::InvoiceVoided(_) => "invoice.voided",
            Self::PaymentCreated(_) => "payment.created",
            Self::PaymentDeleted(_) => "payment.deleted",
            Self::DataImported(_) => "data.imported",
        }
    }

    /// Contenido del evento, para la columna `payload`.
    pub fn payload(&self) -> serde_json::Value {
        let tagged = serde_json::to_value(self).unwrap_or_default();
        tagged.get("payload").cloned().unwrap_or_default()
    }

    /// Reconstruye un evento guardado. `None` si el tipo o el contenido no se reconocen.
    pub fn from_stored(type_name: &str, payload: serde_json::Value) -> Option<Self> {
        let tagged = serde_json::json!({ "type": type_name, "payload": payload });
        serde_json::from_value(tagged).ok()
    }

    /// ¿Revoca este evento al dispositivo `device`?
    pub fn revokes(&self, device: DeviceId) -> bool {
        matches!(self, Self::DeviceRevoked(payload) if payload.id == device)
    }
}
