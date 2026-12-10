//! Escritura del JSON de la exportación en trozos de hasta 64 KiB, por un canal acotado: la memoria no crece con
//! el tamaño del negocio y un cliente lento frena la lectura de la base.

use std::time::Duration;

use rocket::futures::TryStreamExt;
use rocket::tokio::sync::mpsc::Sender;
use rocket::tokio::time::timeout;
use serde_json::Value;

use crate::errors::ApiError;
use crate::repositories::export::Rows;

const CHUNK_BYTES: usize = 64 * 1024;

/// Trozos pendientes de enviar al cliente.
pub struct ChunkWriter {
    buffer: Vec<u8>,
    sender: Sender<Vec<u8>>,
    send_timeout: Duration,
}

/// Tiempo máximo que la exportación espera a que el cliente lea un trozo.
pub const SEND_TIMEOUT: Duration = Duration::from_secs(30);

fn gone() -> ApiError {
    ApiError::Internal("el cliente cerró la descarga".into())
}

fn stalled() -> ApiError {
    ApiError::Internal("el cliente dejó de leer la descarga".into())
}

impl ChunkWriter {
    pub fn new(sender: Sender<Vec<u8>>) -> Self {
        Self::with_timeout(sender, SEND_TIMEOUT)
    }

    /// Con otro plazo de envío (los tests usan uno corto).
    pub fn with_timeout(sender: Sender<Vec<u8>>, send_timeout: Duration) -> Self {
        Self {
            buffer: Vec::with_capacity(CHUNK_BYTES),
            sender,
            send_timeout,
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

    /// Envía lo acumulado; falla si el cliente cerró la descarga o lleva `SEND_TIMEOUT` sin leer. Sin ese plazo,
    /// un cliente que deja de leer retendría la transacción y su conexión del pool sin límite.
    pub async fn flush(&mut self) -> Result<(), ApiError> {
        let chunk = std::mem::replace(&mut self.buffer, Vec::with_capacity(CHUNK_BYTES));
        match timeout(self.send_timeout, self.sender.send(chunk)).await {
            Ok(sent) => sent.map_err(|_| gone()),
            Err(_) => Err(stalled()),
        }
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

#[cfg(test)]
mod tests {
    use rocket::tokio::sync::mpsc;

    use super::*;

    #[rocket::async_test]
    async fn un_cliente_que_no_lee_corta_la_exportacion_al_vencer_el_plazo() {
        let (sender, _never_read) = mpsc::channel(1);
        let mut out = ChunkWriter::with_timeout(sender, Duration::from_millis(40));
        out.text("primer trozo");
        assert!(out.flush().await.is_ok());
        out.text("segundo trozo");
        let stalled = out.flush().await;
        assert!(matches!(stalled, Err(ApiError::Internal(cause)) if cause.contains("dejó de leer")));
    }

    #[rocket::async_test]
    async fn un_cliente_que_cierra_corta_la_exportacion() {
        let (sender, receiver) = mpsc::channel(1);
        drop(receiver);
        let mut out = ChunkWriter::with_timeout(sender, Duration::from_secs(5));
        out.text("trozo");
        assert!(matches!(out.flush().await, Err(ApiError::Internal(cause)) if cause.contains("cerró")));
    }
}
