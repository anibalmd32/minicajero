use rocket::http::{Header, Status};
use rocket::response::{self, Responder};
use rocket::serde::json::Json;
use rocket::{Request, Response};
use serde_json::Value;

use crate::repositories::idempotency_keys::StoredRecord;

/// Respuesta de una operación idempotente: la nueva o la guardada (con `Idempotent-Replayed: true`).
#[derive(Debug, Clone, PartialEq)]
pub struct IdempotentResponse {
    pub status: Status,
    pub body: Value,
    pub replayed: bool,
}

impl IdempotentResponse {
    pub fn fresh(status: Status, body: Value) -> Self {
        Self {
            status,
            body,
            replayed: false,
        }
    }

    pub fn replayed(stored: &StoredRecord) -> Self {
        let code = u16::try_from(stored.status_code).unwrap_or(200);
        Self {
            status: Status::from_code(code).unwrap_or(Status::Ok),
            body: stored.response.clone(),
            replayed: true,
        }
    }
}

impl<'r> Responder<'r, 'static> for IdempotentResponse {
    fn respond_to(self, request: &'r Request<'_>) -> response::Result<'static> {
        let mut response = if self.status == Status::NoContent {
            Response::build().status(Status::NoContent).finalize()
        } else {
            (self.status, Json(self.body)).respond_to(request)?
        };
        if self.replayed {
            response.set_header(Header::new("Idempotent-Replayed", "true"));
        }
        Ok(response)
    }
}
