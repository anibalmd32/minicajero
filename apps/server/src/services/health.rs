use serde::Serialize;

pub const APP_ID: &str = "minicajero";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HealthBody {
    pub app: String,
    pub version: String,
    pub status: String,
}

pub fn current_health() -> HealthBody {
    HealthBody {
        app: APP_ID.to_owned(),
        version: APP_VERSION.to_owned(),
        status: "ok".to_owned(),
    }
}
