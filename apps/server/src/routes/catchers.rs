use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{Catcher, Request, catch};

use crate::errors::ApiErrorBody;

type ErrorResponse = (Status, Json<ApiErrorBody>);

fn error_response(status: Status, message: impl Into<String>) -> ErrorResponse {
    let body = ApiErrorBody {
        error: message.into(),
        details: None,
    };
    (status, Json(body))
}

#[catch(400)]
fn bad_request() -> ErrorResponse {
    error_response(Status::BadRequest, "Solicitud inválida")
}

#[catch(404)]
fn not_found(request: &Request<'_>) -> ErrorResponse {
    let message = format!("Ruta no encontrada: {} {}", request.method(), request.uri().path());
    error_response(Status::NotFound, message)
}

#[catch(413)]
fn payload_too_large() -> ErrorResponse {
    error_response(Status::BadRequest, "El cuerpo de la solicitud es demasiado grande")
}

#[catch(422)]
fn unprocessable() -> ErrorResponse {
    error_response(Status::BadRequest, "Los datos enviados no son válidos")
}

#[catch(500)]
fn internal() -> ErrorResponse {
    error_response(Status::InternalServerError, "Error interno del servidor")
}

#[catch(default)]
fn fallback(status: Status, _: &Request<'_>) -> ErrorResponse {
    let message = status.reason().unwrap_or("Error");
    error_response(status, message)
}

pub fn all() -> Vec<Catcher> {
    rocket::catchers![
        bad_request,
        not_found,
        payload_too_large,
        unprocessable,
        internal,
        fallback
    ]
}
