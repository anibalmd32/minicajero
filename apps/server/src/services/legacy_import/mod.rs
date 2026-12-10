//! `POST /import/legacy`: un negocio vacío sube su respaldo de MiniCajero 1.x y continúa con todo su historial.
//! El archivo se lee entero (en un hilo bloqueante) antes de abrir la transacción de PostgreSQL; la importación
//! es una sola transacción que se revierte si los datos no cuadran con el origen.

mod lines;
mod model;
mod movements;
mod plan;
mod reader;
mod reader_guard;
mod reader_rows;
mod reader_sales;
mod validate;
mod values;
mod writer;

use std::path::{Path, PathBuf};

use rocket::http::Status;
use rocket::tokio::task::spawn_blocking;
use serde_json::json;
use sqlx::{PgConnection, PgPool};

use crate::db;
use crate::errors::ApiError;
use crate::events::{Event, EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyHeader, IdempotentResponse};
use crate::models::UserRole;
use crate::repositories::{dashboard, users};
use crate::services::device_sessions::AuthenticatedDevice;

pub use movements::classify;

/// Copia del archivo subido. Al soltarla se borra siempre, con los archivos `-wal`, `-shm` y `-journal` que
/// SQLite crea al abrirla.
pub struct UploadedBackup(PathBuf);

impl UploadedBackup {
    /// Ruta nueva e irrepetible en la carpeta temporal del sistema.
    pub fn new_path() -> PathBuf {
        Self::new_path_in(&std::env::temp_dir())
    }

    /// Ruta nueva e irrepetible dentro de `dir`. El archivo subido se mueve ahí: debe ser la misma carpeta
    /// donde Rocket guarda las subidas, para que sea un renombrado y no quede una segunda copia.
    pub fn new_path_in(dir: &Path) -> PathBuf {
        dir.join(format!("minicajero-import-{}.sqlite", uuid::Uuid::now_v7()))
    }

    pub fn at(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for UploadedBackup {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let mut path = self.0.clone().into_os_string();
            path.push(suffix);
            let _ = std::fs::remove_file(path);
        }
    }
}

/// 403 si el dispositivo no tiene un usuario dueño (los vinculados con código no lo tienen).
pub async fn ensure_owner(pool: &PgPool, device: &AuthenticatedDevice) -> Result<(), ApiError> {
    let forbidden = || ApiError::Forbidden("Solo el dueño puede importar los datos de MiniCajero 1.x".into());
    let user_id = device.user_id.ok_or_else(forbidden)?;
    let user = users::find(&mut *pool.acquire().await?, &device.scope, user_id).await?;
    user.filter(|user| user.role == UserRole::Owner.as_str())
        .map(|_| ())
        .ok_or_else(forbidden)
}

async fn ensure_empty(conn: &mut PgConnection, device: &AuthenticatedDevice) -> Result<(), ApiError> {
    let counts = dashboard::counts(conn, &device.scope).await?;
    if counts.customers + counts.products + counts.invoices == 0 {
        return Ok(());
    }
    let message = "Solo se puede importar en un negocio sin clientes, productos ni facturas".into();
    Err(ApiError::Conflict { message, details: None })
}

/// Lee el respaldo y prepara el plan en un hilo bloqueante (no ocupa los hilos de las peticiones) y borra la
/// copia al terminar, haya error o no.
async fn read_backup(upload: UploadedBackup) -> Result<(model::LegacyData, plan::ImportPlan), ApiError> {
    let path = upload.path().to_owned();
    let read = spawn_blocking(move || {
        reader::read_legacy(&path).map(|data| {
            let plan = plan::plan(&data);
            (data, plan)
        })
    })
    .await;
    drop(upload);
    read.map_err(|error| ApiError::Internal(error.to_string()))?
}

async fn write_and_verify(
    conn: &mut PgConnection,
    scope: &crate::scope::BusinessScope,
    data: &model::LegacyData,
    plan: &plan::ImportPlan,
) -> Result<crate::dto::imports::ImportSummary, ApiError> {
    writer::write_plan(conn, scope, data, plan).await?;
    writer::verify(conn, scope, data, plan).await
}

/// Importa el respaldo: 403 si no es el dueño, 409 si el negocio tiene datos, 400 si el archivo no es válido.
pub async fn import_legacy(
    pool: &PgPool,
    bus: &EventBus,
    device: &AuthenticatedDevice,
    upload: UploadedBackup,
    idempotency: &IdempotencyHeader,
) -> Result<IdempotentResponse, ApiError> {
    ensure_owner(pool, device).await?;
    if idempotency.0.is_none() {
        ensure_empty(&mut *pool.acquire().await?, device).await?;
    }
    let (data, plan) = read_backup(upload).await?;
    let key = idempotency.request(&json!({ "sha256": data.sha256 }));
    let scope = device.scope;
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, &scope, key.as_ref()).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, &scope).await?;
    ensure_empty(&mut tx, device).await?;
    let summary = write_and_verify(&mut tx, &scope, &data, &plan).await?;
    pending.record(&mut tx, &scope, Event::DataImported(summary)).await?;
    let response = idempotency::finish(&mut tx, &scope, key.as_ref(), Status::Created, &summary).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
