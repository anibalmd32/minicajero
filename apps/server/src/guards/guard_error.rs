//! Error de un guard guardado en la petición para que el catcher responda con su mensaje.

use rocket::Request;

use crate::errors::ApiError;

/// El primer error de guard de la petición.
pub struct GuardError(Option<ApiError>);

impl GuardError {
    /// Recuerda el error (solo el primero de la petición).
    pub fn remember(request: &Request<'_>, error: ApiError) {
        request.local_cache(|| GuardError(Some(error)));
    }

    /// Error recordado, si un guard falló en esta petición.
    pub fn of(request: &Request<'_>) -> Option<ApiError> {
        request.local_cache(|| GuardError(None)).0.clone()
    }
}
