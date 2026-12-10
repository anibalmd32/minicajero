//! Cabeceras de seguridad de todas las respuestas. Rocket (`Shield`) ya pone `X-Content-Type-Options`,
//! `X-Frame-Options` y `Permissions-Policy`; aquí se añaden HSTS, `Referrer-Policy` y `Cache-Control`.

use rocket::fairing::{Fairing, Info, Kind};
use rocket::http::Header;
use rocket::{Request, Response};

const HSTS: &str = "max-age=31536000; includeSubDomains";
const API_PREFIX: &str = "/api/";

/// Fairing de cabeceras de seguridad.
pub struct SecurityHeaders;

#[rocket::async_trait]
impl Fairing for SecurityHeaders {
    fn info(&self) -> Info {
        Info {
            name: "Cabeceras de seguridad",
            kind: Kind::Response,
        }
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        response.set_header(Header::new("Strict-Transport-Security", HSTS));
        response.set_header(Header::new("X-Content-Type-Options", "nosniff"));
        response.set_header(Header::new("Referrer-Policy", "no-referrer"));
        if request.uri().path().as_str().starts_with(API_PREFIX) {
            response.set_header(Header::new("Cache-Control", "no-store"));
        }
    }
}
