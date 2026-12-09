use rocket::State;
use rocket::get;
use rocket::http::Status;
use rocket::serde::json::Json;
use sqlx::PgPool;

use crate::services::health::{HealthBody, HealthStatus, check_health};

#[get("/health")]
pub async fn get_health(pool: &State<PgPool>) -> (Status, Json<HealthBody>) {
    let body = check_health(pool).await;
    let status = match body.status {
        HealthStatus::Ok => Status::Ok,
        HealthStatus::Unavailable => Status::ServiceUnavailable,
    };
    (status, Json(body))
}
