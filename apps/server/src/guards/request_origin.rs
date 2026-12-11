//! Protección de las mutaciones que llegan con cookie: `Origin` permitido y cuerpo JSON.

use rocket::Request;
use rocket::http::{ContentType, Method};

use crate::config::AppConfig;
use crate::errors::ApiError;

fn is_mutation(method: Method) -> bool {
    matches!(method, Method::Post | Method::Put | Method::Patch | Method::Delete)
}

fn authority_of(origin: &str) -> Option<&str> {
    origin.split_once("://").map(|(_, authority)| authority)
}

/// ¿El `Origin` es uno de los permitidos o el mismo sitio que atiende la petición?
pub fn is_allowed_origin(request: &Request<'_>, config: &AppConfig, origin: &str) -> bool {
    let same_host = request
        .headers()
        .get_one("Host")
        .is_some_and(|host| authority_of(origin) == Some(host));
    same_host || config.allowed_origins.iter().any(|allowed| allowed == origin)
}

/// Rutas que reciben un archivo en `multipart/form-data`: solo la importación de 1.x.
const MULTIPART_PATHS: [&str; 1] = ["/api/v1/import/legacy"];

fn accepts_body(request: &Request<'_>) -> bool {
    request.content_type().is_some_and(|content| {
        content.media_type() == ContentType::JSON.media_type()
            || (content.is_form_data() && MULTIPART_PATHS.contains(&request.uri().path().as_str()))
    })
}

fn has_body(request: &Request<'_>) -> bool {
    let length = request
        .headers()
        .get_one("Content-Length")
        .and_then(|value| value.parse::<u64>().ok());
    request.content_type().is_some() || length.is_some_and(|length| length > 0)
}

/// Las mutaciones con cookie exigen un `Origin` permitido (403) y, si traen cuerpo, `application/json` (400), salvo
/// el archivo de la importación de 1.x, que llega en `multipart/form-data`.
pub fn check_cookie_mutation(request: &Request<'_>, config: &AppConfig) -> Result<(), ApiError> {
    if !is_mutation(request.method()) {
        return Ok(());
    }
    let origin = request.headers().get_one("Origin");
    if !origin.is_some_and(|origin| is_allowed_origin(request, config, origin)) {
        return Err(ApiError::Forbidden("Origen no permitido".into()));
    }
    if has_body(request) && !accepts_body(request) {
        return Err(ApiError::BadRequest {
            message: "El cuerpo debe enviarse como application/json".into(),
            details: None,
        });
    }
    Ok(())
}
