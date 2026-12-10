#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::errors::{ApiError, ErrorDetails};
use rocket::http::Status;
use rocket::{get, routes};
use serde_json::{Value, json};

#[get("/conflicto")]
fn conflict() -> Result<&'static str, ApiError> {
    let details = ErrorDetails::from([("code".to_owned(), "Ya está en uso".to_owned())]);
    Err(ApiError::Conflict {
        message: "Ya existe un producto con ese código".into(),
        details: Some(details),
    })
}

#[get("/interno")]
fn internal() -> Result<&'static str, ApiError> {
    Err(ApiError::Internal("detalle privado".into()))
}

#[get("/limite")]
fn too_many() -> Result<&'static str, ApiError> {
    Err(ApiError::TooManyRequests("Demasiados intentos".into()))
}

async fn get_json(path: &str) -> (Status, Value) {
    let rocket = support::test_rocket(support::unreachable_pool())
        .mount("/api/v1/errores", routes![conflict, internal, too_many]);
    let client = support::client_with(rocket).await;
    let response = client.get(path).dispatch().await;
    let status = response.status();
    (status, response.into_json::<Value>().await.expect("cuerpo JSON"))
}

#[rocket::async_test]
async fn api_error_responde_con_detalles() {
    let (status, body) = get_json("/api/v1/errores/conflicto").await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        body,
        json!({ "error": "Ya existe un producto con ese código", "details": { "code": "Ya está en uso" } })
    );
}

#[rocket::async_test]
async fn error_interno_no_filtra_la_causa() {
    let (status, body) = get_json("/api/v1/errores/interno").await;
    assert_eq!(status, Status::InternalServerError);
    assert_eq!(body, json!({ "error": "Error interno del servidor" }));
}

#[rocket::async_test]
async fn limite_de_intentos_responde_429() {
    let (status, body) = get_json("/api/v1/errores/limite").await;
    assert_eq!(status, Status::TooManyRequests);
    assert_eq!(body, json!({ "error": "Demasiados intentos" }));
}

#[get("/ya-no-existe")]
fn gone() -> Status {
    Status::Gone
}

#[rocket::async_test]
async fn el_catcher_por_defecto_responde_en_espanol() {
    let rocket = support::test_rocket(support::unreachable_pool()).mount("/api/v1/errores", routes![gone]);
    let client = support::client_with(rocket).await;
    let response = client.get("/api/v1/errores/ya-no-existe").dispatch().await;
    assert_eq!(response.status(), Status::Gone);
    let body = response.into_json::<Value>().await.expect("cuerpo JSON");
    assert_eq!(body, json!({ "error": "El recurso ya no existe" }));
}
