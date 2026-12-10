use std::net::{IpAddr, Ipv4Addr};

use thiserror::Error;

const DEFAULT_PORT: u16 = 4100;
const DEFAULT_PUBLIC_URL: &str = "http://localhost:4321";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("MC_PORT debe ser un número de puerto válido: {0}")]
    InvalidPort(String),
    #[error("MC_ENV debe ser development, test o production: {0}")]
    InvalidEnv(String),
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
mod tests {
    use super::*;

    fn config_from(pairs: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
        AppConfig::from_lookup(|key| {
            pairs
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn usa_valores_por_defecto() {
        let config = config_from(&[]).unwrap();
        assert_eq!(config.port, 4100);
        assert_eq!(config.env, AppEnv::Development);
        assert_eq!(config.database_url, None);
        assert!(config.allowed_origins.is_empty());
    }

    #[test]
    fn lee_las_variables() {
        let config = config_from(&[
            ("MC_PORT", "5000"),
            ("MC_ENV", "production"),
            ("MC_DATABASE_URL", "postgres://x"),
            ("MC_ALLOWED_ORIGINS", "https://a.com, tauri://localhost,"),
        ])
        .unwrap();
        assert_eq!(config.port, 5000);
        assert_eq!(config.address(), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert_eq!(config.database_url.as_deref(), Some("postgres://x"));
        assert_eq!(config.allowed_origins, ["https://a.com", "tauri://localhost"]);
    }

    #[test]
    fn rechaza_puerto_y_entorno_invalidos() {
        assert!(matches!(
            config_from(&[("MC_PORT", "0")]),
            Err(ConfigError::InvalidPort(_))
        ));
        assert!(matches!(
            config_from(&[("MC_PORT", "x")]),
            Err(ConfigError::InvalidPort(_))
        ));
        assert!(matches!(
            config_from(&[("MC_ENV", "staging")]),
            Err(ConfigError::InvalidEnv(_))
        ));
    }
}
