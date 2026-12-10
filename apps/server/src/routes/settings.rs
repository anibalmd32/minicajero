use rocket::State;
use rocket::serde::json::{Json, Value};
use rocket::{get, put};
use sqlx::PgPool;

use crate::dto::settings::SettingsBody;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::services::settings::{get_settings, update_settings};

#[get("/settings")]
pub async fn get(pool: &State<PgPool>, session: DeviceSession) -> Result<Json<SettingsBody>, ApiError> {
    Ok(Json(get_settings(pool, session.scope()).await?))
}

#[put("/settings", data = "<body>")]
pub async fn put(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&body);
    update_settings(pool, bus, session.scope(), &body, key.as_ref()).await
}
