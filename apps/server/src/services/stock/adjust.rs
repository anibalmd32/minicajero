//! `PATCH /products/:id/stock`: suma (`delta`) o fija (`set`) el stock con un motivo opcional, como 1.x.

use minicajero_domain::text::collapse_spaces;
use minicajero_domain::validation::{IntegerOptions, StringOptions, Validator};
use rocket::http::Status;
use serde_json::Value;
use sqlx::PgPool;

use super::{STOCK_MAX, StockDelta, apply_delta, insufficient_stock, stock_max_exceeded};
use crate::db;
use crate::errors::ApiError;
use crate::events::{EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::models::StockReason;
use crate::scope::{BusinessScope, ProductId};
use crate::services::inputs::as_object;
use crate::services::products::{find_product, load_product};

const REASON_MAX_LENGTH: usize = 200;
const INVALID_ADJUSTMENT: &str = "Revisa el ajuste de stock";

/// Ajuste validado: sumar o fijar, con su nota.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StockAdjustment {
    Delta { delta: i32, note: Option<String> },
    Set { stock: i32, note: Option<String> },
}

fn read_operation(validator: &mut Validator<'_>, has_delta: bool, note: Option<String>) -> StockAdjustment {
    let limit = i64::from(STOCK_MAX);
    if !has_delta {
        let stock = validator.integer(
            "set",
            IntegerOptions {
                min: Some(0),
                max: Some(limit),
            },
        );
        return StockAdjustment::Set {
            stock: i32::try_from(stock).unwrap_or_default(),
            note,
        };
    }
    let delta = validator.integer(
        "delta",
        IntegerOptions {
            min: Some(-limit),
            max: Some(limit),
        },
    );
    if delta == 0 {
        validator.add_error("delta", "Debe ser distinto de 0");
    }
    StockAdjustment::Delta {
        delta: i32::try_from(delta).unwrap_or_default(),
        note,
    }
}

fn rejected(validator: Validator<'_>) -> ApiError {
    match validator.finish_with(INVALID_ADJUSTMENT) {
        Err(errors) => errors.into(),
        Ok(()) => ApiError::BadRequest {
            message: INVALID_ADJUSTMENT.into(),
            details: None,
        },
    }
}

/// Exactamente uno de `delta` (entero distinto de 0) o `set` (entero ≥ 0), y `reason` opcional (200 como máximo).
pub fn parse_adjustment(body: &Value) -> Result<StockAdjustment, ApiError> {
    let mut validator = Validator::new(as_object(body)?);
    let (has_delta, has_set) = (validator.has("delta"), validator.has("set"));
    let note = validator
        .optional_string("reason", &StringOptions::max(REASON_MAX_LENGTH))
        .map(|reason| collapse_spaces(&reason));
    if has_delta == has_set {
        let message = match has_delta {
            true => "Indica solo uno: delta o set",
            false => "Indica delta (sumar o restar) o set (fijar el stock)",
        };
        validator.add_error("delta", message);
        validator.add_error("set", message);
        return Err(rejected(validator));
    }
    let adjustment = read_operation(&mut validator, has_delta, note);
    validator.finish_with(INVALID_ADJUSTMENT)?;
    Ok(adjustment)
}

fn delta_of(adjustment: &StockAdjustment, current: i32) -> (i64, Option<String>) {
    match adjustment {
        StockAdjustment::Delta { delta, note } => (i64::from(*delta), note.clone()),
        StockAdjustment::Set { stock, note } => (i64::from(*stock) - i64::from(current), note.clone()),
    }
}

/// Cambio que produce el ajuste sobre el stock actual; `None` si no cambia nada. 409 si el stock quedaría
/// negativo y 400 si superaría el máximo.
fn change_for(id: ProductId, adjustment: &StockAdjustment, current: i32) -> Result<Option<StockDelta>, ApiError> {
    let (delta, note) = delta_of(adjustment, current);
    if i64::from(current) + delta < 0 {
        return Err(insufficient_stock(current, i32::try_from(-delta).unwrap_or(i32::MAX)));
    }
    if i64::from(current) + delta > i64::from(STOCK_MAX) {
        return Err(stock_max_exceeded());
    }
    let delta = i32::try_from(delta).map_err(|_| stock_max_exceeded())?;
    Ok((delta != 0).then_some(StockDelta {
        product_id: id,
        delta,
        reason: StockReason::Adjustment,
        note,
        invoice_id: None,
    }))
}

/// Ajusta el stock y lo anota en el historial. 404 si el producto no es del negocio, 409 si quedaría negativo y
/// 400 si superaría el máximo. Un ajuste que no cambia el stock no se registra.
pub async fn adjust_stock(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: ProductId,
    adjustment: &StockAdjustment,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let current = find_product(&mut tx, scope, id).await?.stock;
    if let Some(change) = change_for(id, adjustment, current)? {
        apply_delta(&mut tx, &mut pending, scope, &change).await?;
    }
    let product = load_product(&mut tx, scope, id).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Ok, &product).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
