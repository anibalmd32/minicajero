use std::collections::BTreeMap;

use rocket::http::Status;
use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

mod responder;
#[cfg(test)]
mod tests;

pub type ErrorDetails = BTreeMap<String, String>;

/// Cuerpo de toda respuesta de error de la API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ApiErrorBody {
    /// Mensaje para mostrar a la persona, en español.
    pub error: String,
    /// Errores de validación por campo: nombre del campo → mensaje.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub details: Option<ErrorDetails>,
}

#[derive(Debug, Clone, Error)]
pub enum ApiError {
    #[error("{message}")]
    BadRequest {
        message: String,
        details: Option<ErrorDetails>,
    },
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{message}")]
    Conflict {
        message: String,
        details: Option<ErrorDetails>,
    },
    /// La petición original con la misma `Idempotency-Key` sigue en curso: 409 con `Retry-After`.
    #[error("Una petición con esta Idempotency-Key está en curso")]
    IdempotencyInProgress,
    #[error("{0}")]
    TooManyRequests(String),
    #[error("Demasiados intentos. Inténtalo de nuevo en unos minutos")]
    RateLimited { retry_after_seconds: u64 },
    #[error("Error interno del servidor")]
    Internal(String),
}

impl ApiError {
    pub fn status(&self) -> Status {
        match self {
            Self::BadRequest { .. } => Status::BadRequest,
            Self::Unauthorized(_) => Status::Unauthorized,
            Self::Forbidden(_) => Status::Forbidden,
            Self::NotFound(_) => Status::NotFound,
            Self::Conflict { .. } | Self::IdempotencyInProgress => Status::Conflict,
            Self::TooManyRequests(_) | Self::RateLimited { .. } => Status::TooManyRequests,
            Self::Internal(_) => Status::InternalServerError,
        }
    }

    /// Segundos que el cliente debe esperar antes de repetir la petición, si el error lo indica.
    pub fn retry_after_seconds(&self) -> Option<u64> {
        match self {
            Self::RateLimited { retry_after_seconds } => Some(*retry_after_seconds),
            Self::IdempotencyInProgress => Some(1),
            _ => None,
        }
    }

    pub fn body(&self) -> ApiErrorBody {
        let details = match self {
            Self::BadRequest { details, .. } | Self::Conflict { details, .. } => {
                details.clone().filter(|map| !map.is_empty())
            }
            _ => None,
        };
        ApiErrorBody {
            error: self.to_string(),
            details,
        }
    }
}

/// ¿El error es una violación del índice único `constraint`?
pub fn is_unique_violation(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .is_some_and(|database| database.is_unique_violation() && database.constraint() == Some(constraint))
}

/// ¿El error es una violación de la clave foránea `constraint`?
pub fn is_foreign_key_violation(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .is_some_and(|database| database.is_foreign_key_violation() && database.constraint() == Some(constraint))
}

/// ¿PostgreSQL rechazó un **dato**? Clases 22 (dato inválido: nulo en un texto, número fuera de rango, fecha
/// imposible) y 23 (restricción: `CHECK`, clave única o foránea). No depende del idioma de sus mensajes.
pub fn is_rejected_data(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .is_some_and(|code| code.starts_with("22") || code.starts_with("23"))
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.to_string())
    }
}
