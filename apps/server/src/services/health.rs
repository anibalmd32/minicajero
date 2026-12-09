use std::time::Duration;

use rocket::tokio::time::timeout;
use serde::Serialize;
use sqlx::PgPool;

use crate::repositories;

pub const APP_ID: &str = "minicajero";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

const DATABASE_CHECK_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HealthBody {
    pub app: String,
    pub version: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthReport {
    pub healthy: bool,
    pub body: HealthBody,
}

pub async fn check_health(pool: &PgPool) -> HealthReport {
    let database_ok = matches!(
        timeout(DATABASE_CHECK_TIMEOUT, repositories::health::ping(pool)).await,
        Ok(Ok(()))
    );
    if !database_ok {
        tracing::warn!("la base de datos no responde");
    }
    HealthReport {
        healthy: database_ok,
        body: HealthBody {
            app: APP_ID.to_owned(),
            version: APP_VERSION.to_owned(),
            status: if database_ok { "ok" } else { "unavailable" }.to_owned(),
        },
    }
}
