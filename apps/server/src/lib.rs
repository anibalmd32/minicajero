pub mod config;
pub mod db;
pub mod dto;
pub mod errors;
pub mod guards;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod scope;
pub mod security;
pub mod services;
pub mod telemetry;

use rocket::config::LogLevel;
use rocket::{Build, Config, Rocket};
use sqlx::PgPool;

use crate::config::AppConfig;

pub fn build(config: AppConfig, pool: PgPool) -> Rocket<Build> {
    let figment = Config::figment()
        .merge(("port", config.port))
        .merge(("address", config.address()))
        .merge(("log_level", LogLevel::Off))
        .merge(("cli_colors", false))
        .merge(("ident", "MiniCajero"));
    rocket::custom(figment)
        .attach(telemetry::RequestLogger)
        .manage(config)
        .manage(pool)
        .mount("/api/v1", routes::api_routes())
        .register("/", routes::catchers::all())
}
