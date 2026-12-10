use rocket::form::{Form, FromForm};
use rocket::fs::TempFile;
use rocket::{State, post};
use sqlx::PgPool;

use crate::errors::ApiError;
use crate::events::EventBus;
use crate::guards::device_session::DeviceSession;
use crate::idempotency::{IdempotencyHeader, IdempotentResponse};
use crate::services::legacy_import::{UploadedBackup, import_legacy};

/// Formulario multipart con el respaldo de 1.x en el campo `file`.
#[derive(FromForm)]
pub struct LegacyUpload<'r> {
    file: TempFile<'r>,
}

#[post("/import/legacy", data = "<upload>")]
pub async fn legacy(
    pool: &State<PgPool>,
    bus: &State<EventBus>,
    session: DeviceSession,
    idempotency: IdempotencyHeader,
    mut upload: Form<LegacyUpload<'_>>,
) -> Result<IdempotentResponse, ApiError> {
    let backup = UploadedBackup::at(UploadedBackup::new_path());
    upload
        .file
        .copy_to(backup.path())
        .await
        .map_err(|error| ApiError::Internal(format!("no se pudo guardar el respaldo: {error}")))?;
    import_legacy(pool, bus, &session.0, backup, &idempotency).await
}
