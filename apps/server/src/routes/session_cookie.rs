//! Entrega de una sesión nueva: cookie `HttpOnly` en la web y token en el cuerpo para Windows y Android.

use rocket::http::{Cookie, CookieJar, SameSite, Status};
use rocket::serde::json::Json;
use time::Duration;

use crate::dto::session::SessionCreatedBody;
use crate::guards::device_session::SESSION_COOKIE;
use crate::models::Platform;

const SESSION_DAYS: i64 = 90;
const COOKIE_PATH: &str = "/api";

fn session_cookie(token: String) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token))
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Strict)
        .path(COOKIE_PATH)
        .max_age(Duration::days(SESSION_DAYS))
        .build()
}

/// 201 con la sesión. En la web el token va solo en la cookie y no en el cuerpo.
pub fn created_session(cookies: &CookieJar<'_>, mut body: SessionCreatedBody) -> (Status, Json<SessionCreatedBody>) {
    if body.session.device.platform == Platform::Web
        && let Some(token) = body.token.take()
    {
        cookies.add(session_cookie(token));
    }
    (Status::Created, Json(body))
}

/// Borra la cookie de sesión.
pub fn clear_session(cookies: &CookieJar<'_>) {
    cookies.remove(Cookie::build(SESSION_COOKIE).path(COOKIE_PATH).build());
}
