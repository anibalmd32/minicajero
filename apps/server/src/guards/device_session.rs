//! Guard `DeviceSession`: autentica la petición por `Authorization: Bearer` o por la cookie de sesión.

use rocket::Request;
use rocket::request::{FromRequest, Outcome};
use sqlx::PgPool;

use super::guard_error::GuardError;
use super::request_origin::check_cookie_mutation;
use crate::config::AppConfig;
use crate::errors::ApiError;
use crate::scope::BusinessScope;
use crate::services::device_sessions::{AuthenticatedDevice, authenticate};

/// Nombre de la cookie de sesión de la web.
pub const SESSION_COOKIE: &str = "mc_sesion";

/// Dispositivo autenticado de la petición. Produce el `BusinessScope` de toda operación de negocio.
#[derive(Debug, Clone, Copy)]
pub struct DeviceSession(pub AuthenticatedDevice);

impl DeviceSession {
    pub fn scope(&self) -> &BusinessScope {
        &self.0.scope
    }
}

fn unauthorized() -> ApiError {
    ApiError::Unauthorized("Inicia sesión para continuar".into())
}

fn bearer_token(request: &Request<'_>) -> Option<String> {
    let header = request.headers().get_one("Authorization")?;
    let (scheme, token) = header.split_once(' ')?;
    scheme.eq_ignore_ascii_case("Bearer").then(|| token.trim().to_owned())
}

fn cookie_token(request: &Request<'_>) -> Result<String, ApiError> {
    let token = request
        .cookies()
        .get(SESSION_COOKIE)
        .map(|cookie| cookie.value().to_owned())
        .ok_or_else(unauthorized)?;
    let config = request.rocket().state::<AppConfig>().ok_or_else(unauthorized)?;
    check_cookie_mutation(request, config)?;
    Ok(token)
}

async fn resolve(request: &Request<'_>) -> Result<AuthenticatedDevice, ApiError> {
    let token = match bearer_token(request) {
        Some(token) => token,
        None => cookie_token(request)?,
    };
    let pool = request.rocket().state::<PgPool>().ok_or_else(unauthorized)?;
    authenticate(pool, &token).await?.ok_or_else(unauthorized)
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for DeviceSession {
    type Error = ApiError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        match request.local_cache_async(resolve(request)).await {
            Ok(device) => Outcome::Success(Self(*device)),
            Err(error) => {
                GuardError::remember(request, error.clone());
                Outcome::Error((error.status(), error.clone()))
            }
        }
    }
}
