use std::time::Duration;

use rocket::tokio::time::timeout;
use serde::Serialize;
use sqlx::PgPool;
use ts_rs::TS;

use crate::repositories;

pub const APP_ID: &str = "minicajero";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

const DATABASE_CHECK_TIMEOUT: Duration = Duration::from_secs(3);

/// Estado del servidor: `unavailable` si la base de datos no responde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum HealthStatus {
    Ok,
    Unavailable,
}

/// Respuesta de `GET /api/v1/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct HealthBody {
    /// Siempre `minicajero`: identifica la aplicación.
    pub app: String,
    pub version: String,
    pub status: HealthStatus,
}

pub async fn check_health(pool: &PgPool) -> HealthBody {
    let database_ok = matches!(
        timeout(DATABASE_CHECK_TIMEOUT, repositories::health::ping(pool)).await,
        Ok(Ok(()))
    );
    if !database_ok {
        tracing::warn!("la base de datos no responde");
    }
    HealthBody {
        app: APP_ID.to_owned(),
        version: APP_VERSION.to_owned(),
        status: if database_ok {
            HealthStatus::Ok
        } else {
            HealthStatus::Unavailable
        },
    }
}
