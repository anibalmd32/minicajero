pub mod config;
pub mod cors;
pub mod db;
pub mod dto;
pub mod errors;
pub mod events;
pub mod guards;
pub mod idempotency;
pub mod models;
pub mod realtime;
pub mod repositories;
pub mod routes;
pub mod scope;
pub mod security;
pub mod security_headers;
pub mod services;
pub mod telemetry;

use rocket::config::LogLevel;
use rocket::data::{Limits, ToByteUnit};
use rocket::fairing::AdHoc;
use std::sync::Arc;

use rocket::{Build, Config, Rocket};
use sqlx::PgPool;

use crate::config::{AppConfig, AppEnv};
use crate::events::EventBus;
use crate::realtime::connections::ConnectionRegistry;
use crate::security::rate_limits::RateLimits;
use crate::services::exchange_rates::RateSyncer;
use crate::services::exchange_rates::dolar_api::{DolarApiClient, OfficialRateSource, RATE_API_TIMEOUT};
use crate::services::exchange_rates::scheduler::spawn_rate_sync;

fn background_jobs(env: AppEnv, pool: PgPool, bus: EventBus, syncer: Arc<RateSyncer>) -> AdHoc {
    AdHoc::on_liftoff("Tareas periódicas", move |_| {
        Box::pin(async move {
            if env != AppEnv::Test {
                services::maintenance::spawn_cleanup(pool.clone(), bus.clone());
                spawn_rate_sync(pool, bus, syncer);
            }
        })
    })
}

/// 1 MiB por cuerpo JSON; el respaldo de 1.x (formulario multipart con un archivo) admite 512 MiB.
fn body_limits() -> Limits {
    Limits::default()
        .limit("json", 1.mebibytes())
        .limit("string", 1.mebibytes())
        .limit("bytes", 1.mebibytes())
        .limit("form", 64.kibibytes())
        .limit("data-form", 512.mebibytes())
        .limit("file", 512.mebibytes())
}

fn figment(config: &AppConfig) -> rocket::figment::Figment {
    Config::figment()
        .merge(("port", config.port))
        .merge(("address", config.address()))
        .merge(("log_level", LogLevel::Off))
        .merge(("cli_colors", false))
        .merge(("ident", "MiniCajero"))
        .merge(("ip_header", false))
        .merge(("limits", body_limits()))
}

/// Servidor con el cliente real de DolarAPI. Si no se puede preparar, la tasa queda sin sincronizar y el error
/// aparece en el estado de la sincronización.
pub fn build(config: AppConfig, pool: PgPool) -> Rocket<Build> {
    let source: Arc<dyn OfficialRateSource> = match DolarApiClient::new(&config.rate_api_url, RATE_API_TIMEOUT) {
        Ok(client) => Arc::new(client),
        Err(error) => Arc::new(services::exchange_rates::dolar_api::Unavailable(error)),
    };
    build_with_rates(config, pool, source)
}

/// Servidor con otro origen de la tasa oficial (los tests lo simulan).
pub fn build_with_rates(config: AppConfig, pool: PgPool, rates: Arc<dyn OfficialRateSource>) -> Rocket<Build> {
    let bus = EventBus::default();
    let syncer = Arc::new(RateSyncer::new(rates).with_max_jump_percent(config.rate_max_jump_percent));
    rocket::custom(figment(&config))
        .attach(telemetry::RequestLogger)
        .attach(cors::Cors)
        .attach(security_headers::SecurityHeaders)
        .attach(background_jobs(config.env, pool.clone(), bus.clone(), syncer.clone()))
        .manage(syncer)
        .manage(config)
        .manage(RateLimits::default())
        .manage(ConnectionRegistry::default())
        .manage(guards::import_access::ImportGate::default())
        .manage(services::export::ExportGate::default())
        .manage(bus)
        .manage(pool)
        .mount("/api/v1", routes::api_routes())
        .register("/", routes::catchers::all())
}
