use std::net::{IpAddr, Ipv4Addr};

use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

const DEFAULT_PORT: u16 = 4100;
const DEFAULT_PUBLIC_URL: &str = "http://localhost:4321";
const DEFAULT_RATE_API_URL: &str = "https://ve.dolarapi.com/v1/dolares";
const MAX_RATE_JUMP_PERCENT: u32 = 1000;

/// Cambio máximo admitido por defecto entre dos tasas oficiales seguidas, en porcentaje.
pub const DEFAULT_RATE_MAX_JUMP_PERCENT: u32 = 50;

/// Entorno del servidor. Va en `GET /health` para que las herramientas de demo y de pruebas se nieguen a
/// correr contra producción.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum AppEnv {
    Development,
    Test,
    Production,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: Option<String>,
    pub env: AppEnv,
    pub allowed_origins: Vec<String>,
    /// Dirección pública de la web, para los enlaces de vínculo (sin barra final).
    pub public_url: String,
    /// IP de los proxies de confianza (Caddy): solo de ellos se acepta `X-Forwarded-For`.
    pub trusted_proxies: Vec<IpAddr>,
    /// URL de la API de tasas (DolarAPI por defecto).
    pub rate_api_url: String,
    /// Cambio máximo admitido entre dos tasas oficiales seguidas, en porcentaje. 0 desactiva la comprobación
    /// (para aceptar un salto real, como una reconversión monetaria).
    pub rate_max_jump_percent: u32,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("MC_PORT debe ser un número de puerto válido: {0}")]
    InvalidPort(String),
    #[error("MC_ENV debe ser development, test o production: {0}")]
    InvalidEnv(String),
    #[error("MC_TRUSTED_PROXIES debe ser una lista de IP separadas por comas: {0}")]
    InvalidProxy(String),
    #[error("MC_RATE_MAX_JUMP_PERCENT debe ser un número entero entre 0 y 1000: {0}")]
    InvalidRateJump(String),
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        Ok(Self {
            port: parse_port(lookup("MC_PORT"))?,
            database_url: lookup("MC_DATABASE_URL").filter(|url| !url.trim().is_empty()),
            env: parse_env(lookup("MC_ENV"))?,
            allowed_origins: parse_origins(lookup("MC_ALLOWED_ORIGINS")),
            public_url: parse_public_url(lookup("MC_PUBLIC_URL")),
            trusted_proxies: parse_proxies(lookup("MC_TRUSTED_PROXIES"))?,
            rate_api_url: parse_rate_api_url(lookup("MC_RATE_API_URL")),
            rate_max_jump_percent: parse_rate_jump(lookup("MC_RATE_MAX_JUMP_PERCENT"))?,
        })
    }

    pub fn address(&self) -> IpAddr {
        match self.env {
            AppEnv::Production => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            AppEnv::Development | AppEnv::Test => IpAddr::V4(Ipv4Addr::LOCALHOST),
        }
    }
}

fn parse_port(value: Option<String>) -> Result<u16, ConfigError> {
    match value {
        None => Ok(DEFAULT_PORT),
        Some(text) => text
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .ok_or(ConfigError::InvalidPort(text)),
    }
}

fn parse_env(value: Option<String>) -> Result<AppEnv, ConfigError> {
    match value.as_deref().map(str::trim) {
        None | Some("") | Some("development") => Ok(AppEnv::Development),
        Some("test") => Ok(AppEnv::Test),
        Some("production") => Ok(AppEnv::Production),
        Some(other) => Err(ConfigError::InvalidEnv(other.to_owned())),
    }
}

fn parse_public_url(value: Option<String>) -> String {
    let url = value.map(|url| url.trim().trim_end_matches('/').to_owned());
    url.filter(|url| !url.is_empty())
        .unwrap_or_else(|| DEFAULT_PUBLIC_URL.to_owned())
}

fn parse_rate_api_url(value: Option<String>) -> String {
    let url = value.map(|url| url.trim().to_owned()).filter(|url| !url.is_empty());
    url.unwrap_or_else(|| DEFAULT_RATE_API_URL.to_owned())
}

fn parse_rate_jump(value: Option<String>) -> Result<u32, ConfigError> {
    match value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty()) {
        None => Ok(DEFAULT_RATE_MAX_JUMP_PERCENT),
        Some(text) => text
            .parse::<u32>()
            .ok()
            .filter(|percent| *percent <= MAX_RATE_JUMP_PERCENT)
            .ok_or(ConfigError::InvalidRateJump(text)),
    }
}

fn parse_proxies(value: Option<String>) -> Result<Vec<IpAddr>, ConfigError> {
    parse_origins(value)
        .into_iter()
        .map(|ip| ip.parse::<IpAddr>().map_err(|_| ConfigError::InvalidProxy(ip)))
        .collect()
}

fn parse_origins(value: Option<String>) -> Vec<String> {
    value
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
