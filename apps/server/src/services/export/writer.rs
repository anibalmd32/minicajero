//! Escritura del JSON de la exportación en trozos de hasta 64 KiB, por un canal acotado: la memoria no crece con
//! el tamaño del negocio y un cliente lento frena la lectura de la base.

use rocket::futures::TryStreamExt;
use rocket::tokio::sync::mpsc::Sender;
use serde_json::Value;

use crate::errors::ApiError;
use crate::repositories::export::Rows;

const CHUNK_BYTES: usize = 64 * 1024;

/// Trozos pendientes de enviar al cliente.
pub struct ChunkWriter {
    buffer: Vec<u8>,
    sender: Sender<Vec<u8>>,
}

fn gone() -> ApiError {
    ApiError::Internal("el cliente cerró la descarga".into())
}

impl ChunkWriter {
    pub fn new(sender: Sender<Vec<u8>>) -> Self {
        Self {
            buffer: Vec::with_capacity(CHUNK_BYTES),
            sender,
        }
    }

    pub fn text(&mut self, text: &str) {
        self.buffer.extend_from_slice(text.as_bytes());
    }

    pub fn value(&mut self, value: &Value) -> Result<(), ApiError> {
        serde_json::to_writer(&mut self.buffer, value).map_err(|error| ApiError::Internal(error.to_string()))
    }

    async fn flush_if_full(&mut self) -> Result<(), ApiError> {
        if self.buffer.len() < CHUNK_BYTES {
            return Ok(());
        }
        self.flush().await
    }

    /// Envía lo acumulado; falla si el cliente cerró la descarga.
    pub async fn flush(&mut self) -> Result<(), ApiError> {
        let chunk = std::mem::replace(&mut self.buffer, Vec::with_capacity(CHUNK_BYTES));
        self.sender.send(chunk).await.map_err(|_| gone())
    }

    /// Escribe `"name":[fila,fila,...]` leyendo las filas en flujo.
    pub async fn array(&mut self, name: &str, mut rows: Rows<'_>) -> Result<(), ApiError> {
        self.text(&format!(",\"{name}\":["));
        let mut first = true;
        while let Some(row) = rows.try_next().await? {
            if !first {
                self.text(",");
            }
            self.value(&row)?;
            first = false;
            self.flush_if_full().await?;
        }
        self.text("]");
        Ok(())
    }
}
