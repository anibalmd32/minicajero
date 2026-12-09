use rocket::get;
use rocket::serde::json::Json;

use crate::services::health::{HealthBody, current_health};

#[get("/health")]
pub fn get_health() -> Json<HealthBody> {
    Json(current_health())
}
