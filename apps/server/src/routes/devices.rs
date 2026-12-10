use rocket::State;
use rocket::http::{CookieJar, Status};
use rocket::request::FromParam;
use rocket::serde::json::{Json, Value};
use rocket::{delete, get, patch, post};
use sqlx::PgPool;
use uuid::Uuid;

use super::session_cookie::created_session;
use crate::config::AppConfig;
use crate::dto::devices::{DeviceBody, LinkCodeBody};
use crate::dto::session::SessionCreatedBody;
use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::client_ip::ClientIp;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::scope::DeviceId;
use crate::security::rate_limits::RateLimits;
use crate::services::device_link::{create_link_code, link_device, parse_link};
use crate::services::devices::{list_devices, parse_rename, rename_device, revoke_device};

impl<'a> FromParam<'a> for DeviceId {
    type Error = &'a str;

    fn from_param(param: &'a str) -> Result<Self, Self::Error> {
        Uuid::parse_str(param).map(DeviceId).map_err(|_| param)
    }
}

#[post("/devices/link-codes")]
pub async fn post_link_code(
    pool: &State<PgPool>,
    config: &State<AppConfig>,
    session: DeviceSession,
) -> Result<(Status, Json<LinkCodeBody>), ApiError> {
    let code = create_link_code(pool, &session.0, &config.public_url).await?;
    Ok((Status::Created, Json(code)))
}

#[post("/auth/link", format = "json", data = "<body>")]
pub async fn post_link(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    limits: &State<RateLimits>,
    client_ip: ClientIp,
    cookies: &CookieJar<'_>,
    body: Json<Value>,
) -> Result<(Status, Json<SessionCreatedBody>), ApiError> {
    let created = link_device(pool, bus, &limits.link_by_ip, &client_ip.0, parse_link(&body)?).await?;
    Ok(created_session(cookies, created))
}

#[get("/devices")]
pub async fn get_devices(pool: &State<PgPool>, session: DeviceSession) -> Result<Json<Vec<DeviceBody>>, ApiError> {
    Ok(Json(list_devices(pool, &session.0).await?))
}

#[patch("/devices/<id>", data = "<body>")]
pub async fn patch_device(
    pool: &State<PgPool>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: DeviceId,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let name = parse_rename(&body)?;
    let key = idempotency.request(&body);
    rename_device(pool, &session.0, id, &name, key.as_ref()).await
}

#[delete("/devices/<id>")]
pub async fn delete_device(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    id: DeviceId,
) -> Result<IdempotentResponse, ApiError> {
    let key = idempotency.request(&Value::Null);
    revoke_device(pool, bus, &session.0, id, key.as_ref()).await
}
