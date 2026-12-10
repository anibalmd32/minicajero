use rocket::State;
use rocket::http::{CookieJar, Status};
use rocket::serde::json::{Json, Value};
use rocket::{get, post};
use sqlx::PgPool;

use super::session_cookie::{clear_session, created_session};
use crate::dto::session::{SessionBody, SessionCreatedBody};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::services::activation::{activate, parse_activate};
use crate::services::auth::{change_password, current_session, login, logout, parse_login, parse_password_change};

type Created = (Status, Json<SessionCreatedBody>);

#[post("/auth/activate", data = "<body>")]
pub async fn post_activate(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    cookies: &CookieJar<'_>,
    body: Json<Value>,
) -> Result<Created, ApiError> {
    let created = activate(pool, bus, parse_activate(&body)?).await?;
    Ok(created_session(cookies, created))
}

#[post("/auth/login", data = "<body>")]
pub async fn post_login(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    cookies: &CookieJar<'_>,
    body: Json<Value>,
) -> Result<Created, ApiError> {
    let created = login(pool, bus, parse_login(&body)?).await?;
    Ok(created_session(cookies, created))
}

#[get("/auth/session")]
pub async fn get_session(pool: &State<PgPool>, session: DeviceSession) -> Result<Json<SessionBody>, ApiError> {
    Ok(Json(current_session(pool, &session.0).await?))
}

#[post("/auth/logout")]
pub async fn post_logout(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    cookies: &CookieJar<'_>,
    session: DeviceSession,
) -> Result<Status, ApiError> {
    logout(pool, bus, &session.0).await?;
    clear_session(cookies);
    Ok(Status::NoContent)
}

#[post("/auth/password", data = "<body>")]
pub async fn post_password(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    body: Json<Value>,
) -> Result<Status, ApiError> {
    change_password(pool, bus, &session.0, parse_password_change(&body)?).await?;
    Ok(Status::NoContent)
}
