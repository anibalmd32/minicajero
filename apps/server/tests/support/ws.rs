use std::time::Duration;

use rocket::tokio::io::{AsyncReadExt, AsyncWriteExt};
use rocket::tokio::net::TcpStream;
use rocket::tokio::time::timeout;
use serde_json::Value;

/// Lo que llega del servidor.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    Text(Value),
    Close(u16),
    Timeout,
    Ended,
}

/// Cliente WebSocket mínimo para los tests (RFC 6455: texto, cierre y nada más).
pub struct WsClient {
    stream: TcpStream,
}

async fn read_head(stream: &mut TcpStream) -> String {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0_u8; 1];
        if stream.read_exact(&mut byte).await.is_err() {
            break;
        }
        head.push(byte[0]);
    }
    String::from_utf8_lossy(&head).into_owned()
}

impl WsClient {
    /// Abre la conexión; `Err` con la línea de estado si el servidor no acepta el cambio de protocolo.
    pub async fn connect(port: u16, path: &str, headers: &[(&str, &str)]) -> Result<Self, String> {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .map_err(|error| error.to_string())?;
        let extra: String = headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}\r\n"))
            .collect();
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n{extra}\r\n"
        );
        stream
            .write_all(request.as_bytes())
            .await
            .map_err(|error| error.to_string())?;
        let head = read_head(&mut stream).await;
        let status = head.lines().next().unwrap_or_default().to_owned();
        if !status.contains(" 101 ") {
            return Err(status);
        }
        Ok(Self { stream })
    }

    /// Envía un texto (enmascarado con clave cero, como exige el protocolo para el cliente).
    pub async fn send_text(&mut self, text: &str) {
        let payload = text.as_bytes();
        let mut frame = vec![0x81_u8];
        match payload.len() {
            length if length < 126 => frame.push(0x80 | length as u8),
            length => {
                frame.push(0x80 | 126);
                frame.extend_from_slice(&(length as u16).to_be_bytes());
            }
        }
        frame.extend_from_slice(&[0, 0, 0, 0]);
        frame.extend_from_slice(payload);
        self.stream.write_all(&frame).await.expect("enviar");
    }

    async fn read_frame(&mut self) -> Option<(u8, Vec<u8>)> {
        let mut header = [0_u8; 2];
        self.stream.read_exact(&mut header).await.ok()?;
        let length = match header[1] & 0x7f {
            126 => u64::from(self.stream.read_u16().await.ok()?),
            127 => self.stream.read_u64().await.ok()?,
            length => u64::from(length),
        };
        let mut payload = vec![0_u8; usize::try_from(length).ok()?];
        self.stream.read_exact(&mut payload).await.ok()?;
        Some((header[0] & 0x0f, payload))
    }

    /// Siguiente texto o cierre, ignorando los marcos de control.
    pub async fn next(&mut self, wait: Duration) -> Frame {
        loop {
            match timeout(wait, self.read_frame()).await {
                Err(_) => return Frame::Timeout,
                Ok(None) => return Frame::Ended,
                Ok(Some((0x1, payload))) => return Frame::Text(serde_json::from_slice(&payload).expect("JSON")),
                Ok(Some((0x8, payload))) => {
                    let code = payload
                        .get(..2)
                        .map_or(1005, |code| u16::from_be_bytes([code[0], code[1]]));
                    return Frame::Close(code);
                }
                Ok(Some(_)) => {}
            }
        }
    }

    /// Siguiente mensaje de texto; falla si llega otra cosa.
    pub async fn next_text(&mut self) -> Value {
        match self.next(Duration::from_secs(3)).await {
            Frame::Text(value) => value,
            other => panic!("se esperaba un mensaje y llegó {other:?}"),
        }
    }
}
