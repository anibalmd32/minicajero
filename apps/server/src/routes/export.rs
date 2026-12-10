use rocket::futures::stream;
use rocket::http::{ContentType, Header};
use rocket::response::{self, Responder, stream::ByteStream};
use rocket::{Request, State, get};
use sqlx::PgPool;

use crate::errors::ApiError;
use crate::guards::device_session::DeviceSession;
use crate::security::rate_limits::RateLimits;
use crate::services::export::{ExportDownload, ExportGate, start_export};

/// Archivo JSON adjunto, enviado en flujo.
pub struct ExportFile(ExportDownload);

impl<'r> Responder<'r, 'r> for ExportFile {
    fn respond_to(self, request: &'r Request<'_>) -> response::Result<'r> {
        let ExportDownload { filename, chunks } = self.0;
        let body = stream::unfold(chunks, |mut chunks| async move {
            chunks.recv().await.map(|chunk| (chunk, chunks))
        });
        let mut response = ByteStream(body).respond_to(request)?;
        response.set_header(ContentType::JSON);
        response.set_header(Header::new(
            "Content-Disposition",
            format!("attachment; filename=\"{filename}\""),
        ));
        response.set_header(Header::new("Cache-Control", "no-store"));
        Ok(response)
    }
}

#[get("/export")]
pub async fn get(
    pool: &State<PgPool>,
    limits: &State<RateLimits>,
    gate: &State<ExportGate>,
    session: DeviceSession,
) -> Result<ExportFile, ApiError> {
    let download = start_export(pool, &limits.export_by_business, gate, session.scope()).await?;
    Ok(ExportFile(download))
}
