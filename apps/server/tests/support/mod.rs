pub mod auth;
pub mod business;
pub mod customers;
pub mod dashboard;
pub mod invoices;
pub mod keyed;
pub mod legacy;
pub mod live;
pub mod payments;
pub mod products;
pub mod rate_api;
pub mod rate_sync;
pub mod rates;
pub mod settings;
pub mod stock;
pub mod ws;

use std::time::Duration;

use minicajero_server::build;
use minicajero_server::config::{AppConfig, AppEnv};
use rocket::local::asynchronous::Client;
use rocket::serde::json::Json;
use rocket::{Build, Rocket, post};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

const UNREACHABLE_DATABASE: &str = "postgres://nadie:nada@127.0.0.1:9/nada";

pub fn test_config() -> AppConfig {
    AppConfig {
        port: 0,
        database_url: None,
        env: AppEnv::Test,
        allowed_origins: Vec::new(),
        public_url: "https://app.minicajero.test".to_owned(),
        trusted_proxies: Vec::new(),
        rate_api_url: "http://127.0.0.1:9/v1/dolares".to_owned(),
        rate_max_jump_percent: 50,
    }
}

pub fn unreachable_pool() -> PgPool {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy(UNREACHABLE_DATABASE)
        .expect("URL de prueba válida")
}

#[derive(serde::Deserialize)]
pub struct EchoBody {
    pub name: String,
}

#[post("/eco", data = "<body>")]
fn echo(body: Json<EchoBody>) -> String {
    body.into_inner().name
}

pub fn test_rocket(pool: PgPool) -> Rocket<Build> {
    build(test_config(), pool).mount("/api/v1/pruebas", rocket::routes![echo])
}

pub async fn client_with(rocket: Rocket<Build>) -> Client {
    Client::tracked(rocket).await.expect("instancia de Rocket válida")
}

pub async fn client() -> Client {
    client_with(test_rocket(unreachable_pool())).await
}
