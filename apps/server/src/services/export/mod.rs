//! `GET /export`: los datos del negocio en un archivo JSON, leído en una foto coherente y enviado en flujo.
//! El formato está en `apps/server/docs/export-format.md`.

mod writer;

use std::sync::Arc;
use std::time::Duration;

use rocket::tokio;
use rocket::tokio::sync::Semaphore;
use rocket::tokio::sync::mpsc::{self, Receiver};
use rocket::tokio::time::timeout;
use sqlx::PgPool;
use time::OffsetDateTime;

use writer::ChunkWriter;

use crate::db;
use crate::errors::ApiError;
use crate::repositories::{export, settings, snapshots};
use crate::scope::BusinessScope;
use crate::security::attempt_limiter::AttemptLimiter;

/// Versión del formato de exportación.
pub const EXPORT_FORMAT_VERSION: u32 = 1;
const CHANNEL_CHUNKS: usize = 8;

/// Exportaciones que el servidor atiende a la vez. Cada una ocupa una conexión del pool mientras dura.
pub const MAX_CONCURRENT_EXPORTS: usize = 3;
/// Plazo de una exportación completa.
pub const EXPORT_DEADLINE: Duration = Duration::from_secs(10 * 60);

/// Cupo de exportaciones simultáneas de todo el servidor.
#[derive(Clone)]
pub struct ExportGate(Arc<Semaphore>);

impl Default for ExportGate {
    fn default() -> Self {
        Self(Arc::new(Semaphore::new(MAX_CONCURRENT_EXPORTS)))
    }
}

fn busy() -> ApiError {
    ApiError::TooManyRequests("Hay otras exportaciones en curso. Inténtalo de nuevo en un minuto".into())
}

/// Descarga en curso: nombre del archivo y trozos del JSON.
pub struct ExportDownload {
    pub filename: String,
    pub chunks: Receiver<Vec<u8>>,
}

/// `minicajero-<negocio>-<AAAA-MM-DD>.json` con el nombre en minúsculas ASCII y guiones.
pub fn export_filename(business_name: &str, now: OffsetDateTime) -> String {
    let slug: String = business_name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let slug: Vec<&str> = slug.split('-').filter(|part| !part.is_empty()).collect();
    let slug = match slug.join("-") {
        joined if joined.is_empty() => "negocio".to_owned(),
        joined => joined
            .chars()
            .take(40)
            .collect::<String>()
            .trim_end_matches('-')
            .to_owned(),
    };
    let date = minicajero_domain::dates::format_date(minicajero_domain::dates::to_local_date(now));
    format!("minicajero-{slug}-{date}.json")
}

async fn produce(pool: PgPool, scope: BusinessScope, out: &mut ChunkWriter) -> Result<(), ApiError> {
    let mut tx = db::begin(&pool).await?;
    snapshots::read_only_snapshot(&mut tx).await?;
    snapshots::allow_long_statements(&mut tx).await?;
    let exported_at = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339);
    let exported_at = exported_at.map_err(|error| ApiError::Internal(error.to_string()))?;
    out.text(&format!("{{\"format\":\"minicajero-export\",\"version\":{EXPORT_FORMAT_VERSION},\"exported_at\":\"{exported_at}\",\"business\":"));
    out.value(&export::business(&mut tx, &scope).await?)?;
    out.array("customers", export::customers(&mut tx, &scope)).await?;
    out.array("products", export::products(&mut tx, &scope)).await?;
    out.array("invoices", export::invoices(&mut tx, &scope)).await?;
    out.array("payments", export::payments(&mut tx, &scope)).await?;
    out.array("stock_movements", export::stock_movements(&mut tx, &scope))
        .await?;
    out.text("}");
    out.flush().await?;
    db::commit(tx).await
}

/// Empieza la exportación: 429 si el negocio ya exportó en el último minuto. La lectura sigue en segundo plano
/// mientras el cliente descarga; si falla a mitad, el archivo queda incompleto (JSON inválido) y se registra.
pub async fn start_export(
    pool: &PgPool,
    limiter: &AttemptLimiter,
    gate: &ExportGate,
    scope: &BusinessScope,
) -> Result<ExportDownload, ApiError> {
    let slot = gate.0.clone().try_acquire_owned().map_err(|_| busy())?;
    limiter
        .try_reserve(&scope.business_id().to_string())
        .map_err(|retry_after_seconds| ApiError::RateLimited { retry_after_seconds })?;
    let name = settings::find(&mut *pool.acquire().await?, scope)
        .await?
        .map(|row| row.name)
        .unwrap_or_default();
    let (sender, chunks) = mpsc::channel(CHANNEL_CHUNKS);
    let (pool, scope) = (pool.clone(), *scope);
    tokio::spawn(async move {
        let _slot = slot;
        let mut out = ChunkWriter::new(sender);
        match timeout(EXPORT_DEADLINE, produce(pool, scope, &mut out)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::warn!(error = ?error, "la exportación terminó antes de tiempo"),
            Err(_) => tracing::warn!("la exportación superó su plazo y se canceló"),
        }
    });
    Ok(ExportDownload {
        filename: export_filename(&name, OffsetDateTime::now_utc()),
        chunks,
    })
}
