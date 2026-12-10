//! Guard de `POST /import/legacy`. Comprueba **antes** de recibir el archivo que quien sube es el dueño y que
//! queda cupo de importaciones: sin esto cualquier dispositivo podría llenar el disco o la memoria con subidas.

use std::sync::Arc;

use rocket::Request;
use rocket::request::{FromRequest, Outcome};
use sqlx::PgPool;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::device_session::DeviceSession;
use super::guard_error::GuardError;
use crate::errors::ApiError;
use crate::services::device_sessions::AuthenticatedDevice;
use crate::services::legacy_import::ensure_owner;

/// Importaciones que el servidor atiende a la vez. Cada una puede ocupar 512 MiB de disco y bastante memoria.
pub const MAX_CONCURRENT_IMPORTS: usize = 2;

/// Cupo de importaciones simultáneas de todo el servidor.
#[derive(Clone)]
pub struct ImportGate(Arc<Semaphore>);

impl Default for ImportGate {
    fn default() -> Self {
        Self(Arc::new(Semaphore::new(MAX_CONCURRENT_IMPORTS)))
    }
}

/// Dueño autenticado con una plaza de importación, que se libera al terminar la petición.
pub struct ImportAccess {
    pub device: AuthenticatedDevice,
    _slot: OwnedSemaphorePermit,
}

fn busy() -> ApiError {
    ApiError::TooManyRequests("Hay otras importaciones en curso. Inténtalo de nuevo en unos minutos".into())
}

async fn resolve(request: &Request<'_>, device: AuthenticatedDevice) -> Result<ImportAccess, ApiError> {
    let missing = || ApiError::Internal("falta el estado del servidor para importar".into());
    let pool = request.rocket().state::<PgPool>().ok_or_else(missing)?;
    let gate = request.rocket().state::<ImportGate>().ok_or_else(missing)?;
    ensure_owner(pool, &device).await?;
    let slot = gate.0.clone().try_acquire_owned().map_err(|_| busy())?;
    Ok(ImportAccess { device, _slot: slot })
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for ImportAccess {
    type Error = ApiError;

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let session = match DeviceSession::from_request(request).await {
            Outcome::Success(session) => session,
            Outcome::Error(error) => return Outcome::Error(error),
            Outcome::Forward(status) => return Outcome::Forward(status),
        };
        match resolve(request, session.0).await {
            Ok(access) => Outcome::Success(access),
            Err(error) => {
                GuardError::remember(request, error.clone());
                Outcome::Error((error.status(), error))
            }
        }
    }
}
