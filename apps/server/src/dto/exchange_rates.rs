use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use ts_rs::TS;
use uuid::Uuid;

use super::numbers::RateValue;
use crate::models::{RateMode, RateSource};

/// Tasa vigente del negocio según su modo. Campos nulos si aún no hay ninguna tasa.
/// Es también el contenido del evento `rate.changed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RateBody {
    #[ts(type = "string | null")]
    pub id: Option<Uuid>,
    pub rate: Option<RateValue>,
    pub source: Option<RateSource>,
    pub mode: RateMode,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub api_date: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub updated_at: Option<OffsetDateTime>,
}

/// Estado de la sincronización con la API de tasas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RateSyncStatusBody {
    /// El último intento terminó bien.
    pub online: bool,
    /// Hay una sincronización en curso en este servidor.
    pub syncing: bool,
    /// No hay sincronización correcta o la última tiene más de 6 horas.
    pub stale: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub last_attempt_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub last_success_at: Option<OffsetDateTime>,
    pub last_error: Option<String>,
}

/// `GET /exchange-rate`: tasa vigente y estado de la sincronización.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExchangeRateOverview {
    #[serde(flatten)]
    #[ts(flatten)]
    pub current: RateBody,
    pub status: RateSyncStatusBody,
}

/// Registro del historial de tasas: las oficiales y las manuales del negocio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RateHistoryItem {
    #[ts(type = "string")]
    pub id: Uuid,
    pub rate: RateValue,
    pub source: RateSource,
    #[serde(with = "time::serde::rfc3339::option")]
    #[ts(type = "string | null")]
    pub api_date: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub last_checked_at: OffsetDateTime,
}

/// Página del historial de tasas, del más reciente al más antiguo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RateHistoryPage {
    pub items: Vec<RateHistoryItem>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}
