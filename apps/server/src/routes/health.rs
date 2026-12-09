use rocket::State;
use rocket::get;
use rocket::http::Status;
use rocket::serde::json::Json;
use sqlx::PgPool;

use crate::services::health::{HealthBody, check_health};

#[get("/health")]
pub async fn get_health(pool: &State<PgPool>) -> (Status, Json<HealthBody>) {
    let report = check_health(pool).await;
    let status = if report.healthy {
        Status::Ok
    } else {
        Status::ServiceUnavailable
    };
    (status, Json(report.body))
}
