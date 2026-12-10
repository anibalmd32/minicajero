use std::sync::Arc;

use rocket::State;
use rocket::get;
use rocket::serde::json::Json;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::dto::dashboard::Dashboard;
use crate::errors::ApiError;
use crate::guards::device_session::DeviceSession;
use crate::services::dashboard::get_dashboard;
use crate::services::exchange_rates::RateSyncer;

#[get("/dashboard")]
pub async fn get(
    pool: &State<PgPool>,
    syncer: &State<Arc<RateSyncer>>,
    session: DeviceSession,
) -> Result<Json<Dashboard>, ApiError> {
    let now = OffsetDateTime::now_utc();
    Ok(Json(get_dashboard(pool, syncer, session.scope(), now).await?))
}
