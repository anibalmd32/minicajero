use rocket::State;
use rocket::http::Status;
use rocket::post;
use rocket::serde::json::{Json, Value};
use sqlx::PgPool;

use crate::dto::session::SessionCreatedBody;
use crate::errors::ApiError;
use crate::services::activation::{activate, parse_activate};

type Created<T> = (Status, Json<T>);

#[post("/auth/activate", data = "<body>")]
pub async fn post_activate(pool: &State<PgPool>, body: Json<Value>) -> Result<Created<SessionCreatedBody>, ApiError> {
    let input = parse_activate(&body)?;
    let created = activate(pool, input).await?;
    Ok((Status::Created, Json(created)))
}
