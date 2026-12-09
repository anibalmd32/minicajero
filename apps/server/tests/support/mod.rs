use minicajero_server::build;
use minicajero_server::config::{AppConfig, AppEnv};
use rocket::local::asynchronous::Client;
use rocket::serde::json::Json;
use rocket::{Build, Rocket, post};

pub fn test_config() -> AppConfig {
    AppConfig {
        port: 0,
        database_url: None,
        env: AppEnv::Test,
        allowed_origins: Vec::new(),
    }
}

#[derive(serde::Deserialize)]
pub struct EchoBody {
    pub name: String,
}

#[post("/eco", data = "<body>")]
fn echo(body: Json<EchoBody>) -> String {
    body.into_inner().name
}

pub fn test_rocket() -> Rocket<Build> {
    build(test_config()).mount("/api/v1/pruebas", rocket::routes![echo])
}

pub async fn client() -> Client {
    Client::tracked(test_rocket())
        .await
        .expect("instancia de Rocket válida")
}
