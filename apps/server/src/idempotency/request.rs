use rocket::Request;
use rocket::request::{FromRequest, Outcome};
use serde_json::Value;
use uuid::Uuid;

use crate::errors::ApiError;
use crate::guards::guard_error::GuardError;
use crate::security::secrets::sha256;

const HEADER: &str = "Idempotency-Key";

/// Cabecera `Idempotency-Key` (UUID) con el método y la ruta de la petición. Opcional.
#[derive(Debug, Clone)]
pub struct IdempotencyKey {
    key: Uuid,
    method: String,
    path: String,
}

/// Clave lista para usar: incluye el hash de método, ruta y cuerpo.
#[derive(Debug, Clone)]
pub struct IdempotencyRequest {
    pub key: Uuid,
    pub request_hash: Vec<u8>,
}

impl IdempotencyKey {
    /// Une la clave con el cuerpo (JSON canónico: `serde_json` ordena las claves).
    pub fn with_body(&self, body: &Value) -> IdempotencyRequest {
        let canonical = format!("{} {}\n{}", self.method, self.path, body);
        IdempotencyRequest {
            key: self.key,
            request_hash: sha256(canonical.as_bytes()),
        }
    }
}

/// Guard: `None` si la petición no trae la cabecera; 400 si no es un UUID.
#[derive(Debug, Clone)]
pub struct IdempotencyHeader(pub Option<IdempotencyKey>);

impl IdempotencyHeader {
    /// Clave unida al cuerpo, si la hay.
    pub fn request(&self, body: &Value) -> Option<IdempotencyRequest> {
        self.0.as_ref().map(|key| key.with_body(body))
    }
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for IdempotencyHeader {
    type Error = ApiError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let Some(header) = request.headers().get_one(HEADER) else {
            return Outcome::Success(Self(None));
        };
        match Uuid::parse_str(header.trim()) {
            Ok(key) => Outcome::Success(Self(Some(IdempotencyKey {
                key,
                method: request.method().to_string(),
                path: request.uri().path().to_string(),
            }))),
            Err(_) => {
                let error = ApiError::BadRequest {
                    message: "Idempotency-Key debe ser un UUID".into(),
                    details: None,
                };
                GuardError::remember(request, error.clone());
                Outcome::Error((error.status(), error))
            }
        }
    }
}
