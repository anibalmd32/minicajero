//! Configuración del negocio (`GET` y `PUT /settings`), sobre las columnas de `businesses`.

mod changes;

use minicajero_domain::Percent;
use rocket::http::Status;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

pub use changes::{FIELDS, apply_changes, changed_fields};

use crate::db;
use crate::dto::numbers::PercentValue;
use crate::dto::settings::{SettingsBody, SettingsChangedPayload};
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::DisplayCurrency;
use crate::repositories::settings::{self, SettingsRow};
use crate::scope::BusinessScope;
use crate::services::inputs::as_object;

/// Forma de la API de una configuración guardada.
pub fn to_body(row: &SettingsRow) -> SettingsBody {
    SettingsBody {
        business_name: row.name.clone(),
        business_rif: row.rif.clone().unwrap_or_default(),
        business_address: row.address.clone().unwrap_or_default(),
        business_phone: row.phone.clone().unwrap_or_default(),
        iva_percent: PercentValue(Percent::from_scaled(row.tax_percent_scaled).unwrap_or_default()),
        display_currency: DisplayCurrency::parse(&row.display_currency).unwrap_or(DisplayCurrency::Usd),
        low_stock_threshold: row.low_stock_threshold,
    }
}

async fn load(conn: &mut PgConnection, scope: &BusinessScope) -> Result<SettingsRow, ApiError> {
    settings::find(conn, scope)
        .await?
        .ok_or_else(|| ApiError::NotFound("El negocio no existe".into()))
}

/// Configuración vigente del negocio.
pub async fn get_settings(pool: &PgPool, scope: &BusinessScope) -> Result<SettingsBody, ApiError> {
    let mut conn = pool.acquire().await?;
    Ok(to_body(&load(&mut conn, scope).await?))
}

/// Actualización parcial: solo se validan y guardan los campos presentes. Si nada cambia, no hay evento.
pub async fn update_settings(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    body: &Value,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let body = as_object(body)?;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let current = load(&mut tx, scope).await?;
    let next = apply_changes(body, &current)?;
    let changed = changed_fields(&current, &next);
    let settings = to_body(&next);
    if !changed.is_empty() {
        settings::update(&mut tx, scope, &next).await?;
        let payload = SettingsChangedPayload {
            changed,
            settings: settings.clone(),
        };
        pending.record(&mut tx, scope, Event::SettingsChanged(payload)).await?;
    }
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &settings).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
