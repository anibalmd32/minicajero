use std::collections::BTreeMap;

use rocket::Request;
use rocket::http::Status;
use rocket::response::{self, Responder};
use rocket::serde::json::Json;
use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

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
    #[error("{0}")]
    TooManyRequests(String),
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
            Self::Conflict { .. } => Status::Conflict,
            Self::TooManyRequests(_) => Status::TooManyRequests,
            Self::Internal(_) => Status::InternalServerError,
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

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.to_string())
    }
}

impl<'r> Responder<'r, 'static> for ApiError {
    fn respond_to(self, request: &'r Request<'_>) -> response::Result<'static> {
        if let Self::Internal(cause) = &self {
            tracing::error!(cause = %cause, path = %request.uri(), "error interno");
        }
        (self.status(), Json(self.body())).respond_to(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_variante_tiene_su_estado() {
        let bad = ApiError::BadRequest {
            message: "Datos inválidos".into(),
            details: None,
        };
        assert_eq!(bad.status(), Status::BadRequest);
        assert_eq!(ApiError::Unauthorized("x".into()).status(), Status::Unauthorized);
        assert_eq!(ApiError::NotFound("x".into()).status(), Status::NotFound);
        assert_eq!(ApiError::TooManyRequests("x".into()).status(), Status::TooManyRequests);
        assert_eq!(ApiError::Internal("x".into()).status(), Status::InternalServerError);
    }

    #[test]
    fn el_error_interno_no_expone_la_causa() {
        let body = ApiError::Internal("contraseña de la base".into()).body();
        assert_eq!(body.error, "Error interno del servidor");
    }

    #[test]
    fn omite_detalles_vacios() {
        let conflict = ApiError::Conflict {
            message: "Ya existe".into(),
            details: Some(ErrorDetails::new()),
        };
        let json = serde_json::to_value(conflict.body()).unwrap();
        assert_eq!(json, serde_json::json!({ "error": "Ya existe" }));
    }
}
