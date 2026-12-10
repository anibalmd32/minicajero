#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{ContentType, Status};
use serde_json::{Value, json};

async fn json_of(response: rocket::local::asynchronous::LocalResponse<'_>) -> Value {
    response.into_json::<Value>().await.expect("cuerpo JSON")
}

#[rocket::async_test]
async fn health_responde_503_sin_base_y_el_proceso_sigue() {
    let client = support::client().await;
    for _ in 0..2 {
        let response = client.get("/api/v1/health").dispatch().await;
        assert_eq!(response.status(), Status::ServiceUnavailable);
        assert_eq!(response.content_type(), Some(ContentType::JSON));
        let body = json_of(response).await;
        assert_eq!(
            body,
            json!({ "app": "minicajero", "version": env!("CARGO_PKG_VERSION"), "status": "unavailable", "env": "test" })
        );
    }
}

#[rocket::async_test]
async fn cada_respuesta_lleva_identificador_de_peticion() {
    let client = support::client().await;
    let response = client.get("/api/v1/health").dispatch().await;
    let request_id = response.headers().get_one("X-Request-Id").expect("cabecera");
    assert!(uuid::Uuid::parse_str(request_id).is_ok());
}

#[rocket::async_test]
async fn ruta_inexistente_responde_404_con_error() {
    let client = support::client().await;
    let response = client.get("/api/v1/no-existe").dispatch().await;
    assert_eq!(response.status(), Status::NotFound);
    let body = json_of(response).await;
    assert_eq!(body, json!({ "error": "Ruta no encontrada: GET /api/v1/no-existe" }));
}

#[rocket::async_test]
async fn json_mal_formado_responde_400_con_error() {
    let client = support::client().await;
    let response = client
        .post("/api/v1/pruebas/eco")
        .header(ContentType::JSON)
        .body("{ no es json")
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::BadRequest);
    let body = json_of(response).await;
    assert_eq!(body, json!({ "error": "Solicitud inválida" }));
}

#[rocket::async_test]
async fn json_con_campos_invalidos_responde_400() {
    let client = support::client().await;
    let response = client
        .post("/api/v1/pruebas/eco")
        .header(ContentType::JSON)
        .body(r#"{ "name": 3 }"#)
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::BadRequest);
    let body = json_of(response).await;
    assert_eq!(body, json!({ "error": "Los datos enviados no son válidos" }));
}

#[rocket::async_test]
async fn json_valido_llega_a_la_ruta() {
    let client = support::client().await;
    let response = client
        .post("/api/v1/pruebas/eco")
        .header(ContentType::JSON)
        .body(r#"{ "name": "Ana" }"#)
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.into_string().await.as_deref(), Some("Ana"));
}
