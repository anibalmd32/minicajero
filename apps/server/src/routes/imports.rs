use rocket::form::{Form, FromForm};
use rocket::fs::TempFile;
use rocket::{Config, State, post};
use sqlx::PgPool;

use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::import_access::ImportAccess;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::services::legacy_import::{UploadedBackup, import_legacy};

/// Formulario multipart con el respaldo de 1.x en el campo `file`.
#[derive(FromForm)]
pub struct LegacyUpload<'r> {
    file: TempFile<'r>,
}

/// `ImportAccess` va antes que el formulario: Rocket evalúa los guards de la petición antes de leer el cuerpo,
/// así que quien no es el dueño, o llega sin cupo, no llega a subir nada.
#[post("/import/legacy", data = "<upload>")]
pub async fn legacy(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    config: &Config,
    access: ImportAccess,
    idempotency: IdempotencyHeader,
    mut upload: Form<LegacyUpload<'_>>,
) -> Result<IdempotentResponse, ApiError> {
    let backup = UploadedBackup::at(UploadedBackup::new_path_in(&config.temp_dir.relative()));
    upload
        .file
        .persist_to(backup.path())
        .await
        .map_err(|error| ApiError::Internal(format!("no se pudo guardar el respaldo: {error}")))?;
    import_legacy(pool, bus, &access.device, backup, &idempotency).await
}
