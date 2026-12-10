pub mod config;
pub mod cors;
pub mod db;
pub mod dto;
pub mod errors;
pub mod events;
pub mod guards;
pub mod models;
pub mod realtime;
pub mod repositories;
pub mod routes;
pub mod scope;
pub mod security;
pub mod services;
pub mod telemetry;

use rocket::config::LogLevel;
use rocket::fairing::AdHoc;
use rocket::{Build, Config, Rocket};
use sqlx::PgPool;

use crate::config::{AppConfig, AppEnv};
use crate::events::EventBus;
use crate::realtime::connections::ConnectionRegistry;
use crate::security::rate_limits::RateLimits;

fn background_jobs(env: AppEnv, pool: PgPool, bus: EventBus) -> AdHoc {
    AdHoc::on_liftoff("Tareas periódicas", move |_| {
        Box::pin(async move {
            if env != AppEnv::Test {
                services::maintenance::spawn_cleanup(pool, bus);
            }
        })
    })
}

fn figment(config: &AppConfig) -> rocket::figment::Figment {
    Config::figment()
        .merge(("port", config.port))
        .merge(("address", config.address()))
        .merge(("log_level", LogLevel::Off))
        .merge(("cli_colors", false))
        .merge(("ident", "MiniCajero"))
        .merge(("ip_header", false))
}

pub fn build(config: AppConfig, pool: PgPool) -> Rocket<Build> {
    let bus = EventBus::default();
    rocket::custom(figment(&config))
        .attach(telemetry::RequestLogger)
        .attach(cors::Cors)
        .attach(background_jobs(config.env, pool.clone(), bus.clone()))
        .manage(config)
        .manage(RateLimits::default())
        .manage(ConnectionRegistry::default())
        .manage(bus)
        .manage(pool)
        .mount("/api/v1", routes::api_routes())
        .register("/", routes::catchers::all())
}
