mod accounts;
mod businesses;
mod cli;
mod keys;

use std::process::ExitCode;

use clap::Parser;
use minicajero_server::config::AppConfig;
use minicajero_server::db;
use sqlx::PgPool;

use crate::cli::{Cli, Command};

fn connect() -> Result<PgPool, String> {
    let config = AppConfig::from_env().map_err(|error| format!("configuración inválida: {error}"))?;
    let url = config.database_url.ok_or_else(|| "falta MC_DATABASE_URL".to_owned())?;
    db::lazy_pool(&url).map_err(|error| format!("MC_DATABASE_URL no es válida: {error}"))
}

async fn run(cli: Cli) -> Result<(), String> {
    let pool = connect()?;
    match cli.command {
        Command::Keys(command) => keys::run(&pool, command).await,
        Command::Businesses(command) => businesses::run(&pool, command).await,
        Command::Devices(command) => accounts::run(&pool, command).await,
        Command::ResetPassword { email } => accounts::reset(&pool, &email).await,
    }
}

#[rocket::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
