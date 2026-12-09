use std::process::ExitCode;

use minicajero_server::build;
use minicajero_server::config::AppConfig;
use minicajero_server::telemetry;

#[rocket::main]
async fn main() -> ExitCode {
    telemetry::init();
    let config = match AppConfig::from_env() {
        Ok(config) => config,
        Err(error) => {
            tracing::error!(error = %error, "configuración inválida");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(port = config.port, "servidor arrancando");
    match build(config).launch().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = %error, "el servidor no pudo arrancar");
            ExitCode::FAILURE
        }
    }
}
