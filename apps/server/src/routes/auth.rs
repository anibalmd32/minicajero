use rocket::State;
use rocket::http::{CookieJar, Status};
use rocket::serde::json::{Json, Value};
use rocket::{get, post};
use sqlx::PgPool;

use super::session_cookie::{clear_session, created_session};
use crate::dto::session::{SessionBody, SessionCreatedBody};
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::client_ip::ClientIp;
use crate::guards::device_session::DeviceSession;
use crate::security::rate_limits::RateLimits;
use crate::services::activation::parse_activate;
use crate::services::auth::{current_session, logout, parse_login, parse_password_change};
use crate::services::limited::{activate_limited, change_password_limited, login_limited};

type Created = (Status, Json<SessionCreatedBody>);

#[post("/auth/activate", format = "json", data = "<body>")]
pub async fn post_activate(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    limits: &State<RateLimits>,
    client_ip: ClientIp,
    cookies: &CookieJar<'_>,
    body: Json<Value>,
) -> Result<Created, ApiError> {
    let input = parse_activate(&body)?;
    let created = activate_limited(pool, bus, limits, &client_ip.0, input).await?;
    Ok(created_session(cookies, created))
}

#[post("/auth/login", format = "json", data = "<body>")]
pub async fn post_login(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    limits: &State<RateLimits>,
    client_ip: ClientIp,
    cookies: &CookieJar<'_>,
    body: Json<Value>,
) -> Result<Created, ApiError> {
    let input = parse_login(&body)?;
    let created = login_limited(pool, bus, limits, &client_ip.0, input).await?;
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
    limits: &State<RateLimits>,
    session: DeviceSession,
    body: Json<Value>,
) -> Result<Status, ApiError> {
    let input = parse_password_change(&body)?;
    change_password_limited(pool, bus, limits, &session.0, input).await?;
    Ok(Status::NoContent)
}
