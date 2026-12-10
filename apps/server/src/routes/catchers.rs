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

#[catch(429)]
fn too_many_requests(request: &Request<'_>) -> ErrorResponse {
    guard_or(request, Status::TooManyRequests, "Demasiadas solicitudes")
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

/// Mensaje en español de un estado HTTP sin catcher propio.
fn spanish_reason(status: Status) -> &'static str {
    match status.code {
        405 => "Método no permitido",
        406 => "Formato de respuesta no disponible",
        408 => "La solicitud tardó demasiado",
        409 => "Conflicto con el estado actual",
        410 => "El recurso ya no existe",
        411 => "Falta la longitud del cuerpo",
        415 => "Tipo de contenido no admitido",
        429 => "Demasiadas solicitudes",
        501 => "Función no implementada",
        503 => "Servicio no disponible",
        code if code >= 500 => "Error del servidor",
        _ => "Solicitud no válida",
    }
}

#[catch(default)]
fn fallback(status: Status, _: &Request<'_>) -> ErrorResponse {
    error_response(status, spanish_reason(status))
}

pub fn all() -> Vec<Catcher> {
    rocket::catchers![
        bad_request,
        unauthorized,
        forbidden,
        too_many_requests,
        not_found,
        payload_too_large,
        unprocessable,
        internal,
        fallback
    ]
}
