//! Cliente de DolarAPI (`GET https://ve.dolarapi.com/v1/dolares`) detrás de un trait: los tests lo simulan y
//! nunca salen a internet.

mod parse;

use std::time::Duration;

use serde_json::Value;

pub use parse::{OfficialRate, RateApiError, parse_official_rate};

/// URL por defecto de la API de tasas.
pub const DEFAULT_RATE_API_URL: &str = "https://ve.dolarapi.com/v1/dolares";

/// Tiempo máximo de espera de la API de tasas.
pub const RATE_API_TIMEOUT: Duration = Duration::from_secs(10);

/// Tamaño máximo aceptado de la respuesta (la real ocupa unos cientos de bytes).
const MAX_BODY_BYTES: usize = 256 * 1024;

/// Identificación genérica del cliente HTTP: no revela versión ni negocio.
const USER_AGENT: &str = "MiniCajero";

/// Origen de la tasa oficial.
#[rocket::async_trait]
pub trait OfficialRateSource: Send + Sync {
    /// Consulta la tasa oficial. Cualquier fallo vuelve como `RateApiError` con un mensaje para el operador.
    async fn fetch_official(&self) -> Result<OfficialRate, RateApiError>;
}

/// Cliente HTTP real de DolarAPI.
pub struct DolarApiClient {
    client: reqwest::Client,
    url: String,
}

fn request_error(error: &reqwest::Error) -> RateApiError {
    tracing::warn!(cause = %error, "la consulta a la API de tasas falló");
    if error.is_timeout() {
        return RateApiError::new("La API de tasas no respondió a tiempo");
    }
    RateApiError::new("Sin conexión a internet o la API de tasas no está disponible")
}

fn not_json() -> RateApiError {
    RateApiError::new("La API de tasas devolvió una respuesta que no es JSON")
}

impl DolarApiClient {
    /// Cliente con su URL y tiempo máximo de espera.
    pub fn new(url: &str, timeout: Duration) -> Result<Self, RateApiError> {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(USER_AGENT)
            .build()
            .map_err(|_| RateApiError::new("No se pudo preparar el cliente de la API de tasas"))?;
        Ok(Self {
            client,
            url: url.to_owned(),
        })
    }

    async fn read_body(mut response: reqwest::Response) -> Result<Vec<u8>, RateApiError> {
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|error| request_error(&error))? {
            if body.len() + chunk.len() > MAX_BODY_BYTES {
                return Err(not_json());
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

#[rocket::async_trait]
impl OfficialRateSource for DolarApiClient {
    async fn fetch_official(&self) -> Result<OfficialRate, RateApiError> {
        let response = self
            .client
            .get(&self.url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|error| request_error(&error))?;
        let status = response.status();
        if !status.is_success() {
            return Err(RateApiError(format!(
                "La API de tasas respondió con el estado {}",
                status.as_u16()
            )));
        }
        let body = Self::read_body(response).await?;
        let payload: Value = serde_json::from_slice(&body).map_err(|_| not_json())?;
        parse_official_rate(&payload)
    }
}

/// Origen que siempre falla: se usa si el cliente HTTP no se pudo preparar al arrancar.
pub struct Unavailable(pub RateApiError);

#[rocket::async_trait]
impl OfficialRateSource for Unavailable {
    async fn fetch_official(&self) -> Result<OfficialRate, RateApiError> {
        Err(self.0.clone())
    }
}
