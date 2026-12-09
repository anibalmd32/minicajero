use std::time::Instant;

use rocket::fairing::{Fairing, Info, Kind};
use rocket::http::Header;
use rocket::{Request, Response};

use crate::guards::request_id::RequestId;

pub const REQUEST_ID_HEADER: &str = "X-Request-Id";

struct RequestStart(Instant);

pub struct RequestLogger;

pub fn init() {
    let installed = tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_current_span(false)
        .with_span_list(false)
        .with_target(false)
        .try_init();
    if installed.is_err() {
        tracing::debug!("el registro de eventos ya estaba iniciado");
    }
}

#[rocket::async_trait]
impl Fairing for RequestLogger {
    fn info(&self) -> Info {
        Info {
            name: "Registro de peticiones",
            kind: Kind::Request | Kind::Response,
        }
    }

    async fn on_request(&self, request: &mut Request<'_>, _: &mut rocket::Data<'_>) {
        request.local_cache(|| RequestStart(Instant::now()));
        RequestId::of(request);
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        let request_id = RequestId::of(request).to_string();
        let started = request.local_cache(|| RequestStart(Instant::now())).0;
        tracing::info!(
            request_id = %request_id,
            method = %request.method(),
            path = %request.uri().path(),
            status = response.status().code,
            duration_ms = started.elapsed().as_millis() as u64,
            "petición"
        );
        response.set_header(Header::new(REQUEST_ID_HEADER, request_id));
    }
}
