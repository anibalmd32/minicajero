use std::process::ExitCode;

use minicajero_server::config::AppConfig;
use minicajero_server::{build, db, telemetry};
use sqlx::PgPool;

async fn prepare() -> Result<(AppConfig, PgPool), String> {
    let config = AppConfig::from_env().map_err(|error| format!("configuración inválida: {error}"))?;
    let database_url = config
        .database_url
        .clone()
        .ok_or_else(|| "falta MC_DATABASE_URL".to_owned())?;
    let pool = db::lazy_pool(&database_url).map_err(|error| format!("MC_DATABASE_URL no es válida: {error}"))?;
    db::migrate(&pool)
        .await
        .map_err(|error| format!("no se pudieron aplicar las migraciones: {error}"))?;
    Ok((config, pool))
}

#[rocket::main]
async fn main() -> ExitCode {
    telemetry::init();
    let (config, pool) = match prepare().await {
        Ok(prepared) => prepared,
        Err(error) => {
            tracing::error!(error = %error, "el servidor no puede arrancar");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(port = config.port, "migraciones aplicadas, servidor arrancando");
    match build(config, pool).launch().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = %error, "el servidor no pudo arrancar");
            ExitCode::FAILURE
        }
    }
}
