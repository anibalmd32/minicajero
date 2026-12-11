//! CORS con lista cerrada (`MC_ALLOWED_ORIGINS`): solo esos orígenes pueden leer respuestas con credenciales.

use rocket::fairing::{Fairing, Info, Kind};
use rocket::http::{Header, Method, Status};
use rocket::{Request, Response};

use crate::config::AppConfig;

const ALLOWED_METHODS: &str = "GET, POST, PUT, PATCH, DELETE, OPTIONS";
const ALLOWED_HEADERS: &str = "Authorization, Content-Type, Idempotency-Key";
const EXPOSED_HEADERS: &str = "X-Request-Id, Retry-After, Idempotent-Replayed, Content-Disposition";
const PREFLIGHT_MAX_AGE_SECONDS: &str = "600";

/// Fairing de CORS.
pub struct Cors;

fn allowed_origin(request: &Request<'_>) -> Option<String> {
    let origin = request.headers().get_one("Origin")?;
    let config = request.rocket().state::<AppConfig>()?;
    config
        .allowed_origins
        .iter()
        .any(|allowed| allowed == origin)
        .then(|| origin.to_owned())
}

fn answer_preflight(response: &mut Response<'_>) {
    response.set_status(Status::NoContent);
    response.set_sized_body(0, std::io::Cursor::new(Vec::new()));
    response.remove_header("Content-Type");
    response.set_header(Header::new("Access-Control-Allow-Methods", ALLOWED_METHODS));
    response.set_header(Header::new("Access-Control-Allow-Headers", ALLOWED_HEADERS));
    response.set_header(Header::new("Access-Control-Max-Age", PREFLIGHT_MAX_AGE_SECONDS));
}

#[rocket::async_trait]
impl Fairing for Cors {
    fn info(&self) -> Info {
        Info {
            name: "CORS",
            kind: Kind::Response,
        }
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        response.adjoin_header(Header::new("Vary", "Origin"));
        let Some(origin) = allowed_origin(request) else {
            return;
        };
        if request.method() == Method::Options {
            answer_preflight(response);
        }
        response.set_header(Header::new("Access-Control-Allow-Origin", origin));
        response.set_header(Header::new("Access-Control-Allow-Credentials", "true"));
        response.set_header(Header::new("Access-Control-Expose-Headers", EXPOSED_HEADERS));
    }
}
