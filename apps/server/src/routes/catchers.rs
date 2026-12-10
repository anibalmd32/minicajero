use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{Catcher, Request, catch};

use crate::errors::ApiErrorBody;
use crate::guards::guard_error::GuardError;

type ErrorResponse = (Status, Json<ApiErrorBody>);

fn error_response(status: Status, message: impl Into<String>) -> ErrorResponse {
    let body = ApiErrorBody {
        error: message.into(),
        details: None,
    };
    (status, Json(body))
}

fn guard_or(request: &Request<'_>, status: Status, message: &str) -> ErrorResponse {
    match GuardError::of(request).filter(|error| error.status() == status) {
        Some(error) => (status, Json(error.body())),
        None => error_response(status, message),
    }
}

#[catch(400)]
fn bad_request(request: &Request<'_>) -> ErrorResponse {
    guard_or(request, Status::BadRequest, "Solicitud inválida")
}

#[catch(401)]
fn unauthorized(request: &Request<'_>) -> ErrorResponse {
    guard_or(request, Status::Unauthorized, "Inicia sesión para continuar")
}

#[catch(403)]
fn forbidden(request: &Request<'_>) -> ErrorResponse {
    guard_or(request, Status::Forbidden, "No tienes permiso para esta acción")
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
fn internal(request: &Request<'_>) -> ErrorResponse {
    guard_or(request, Status::InternalServerError, "Error interno del servidor")
}

#[catch(default)]
fn fallback(status: Status, _: &Request<'_>) -> ErrorResponse {
    let message = status.reason().unwrap_or("Error");
    error_response(status, message)
}

pub fn all() -> Vec<Catcher> {
    rocket::catchers![
        bad_request,
        unauthorized,
        forbidden,
        not_found,
        payload_too_large,
        unprocessable,
        internal,
        fallback
    ]
}
