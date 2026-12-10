#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::scope::DeviceId;
use minicajero_server::services::account_admin::{reset_password, revoke_device};
use rocket::futures::future::join_all;
use rocket::http::{ContentType, Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body, send, send_json};

const PASSWORD_PATH: &str = "/api/v1/auth/password";

async fn client(pool: &PgPool) -> Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

async fn session_status(client: &Client, token: &str) -> Status {
    send(client, Method::Get, "/api/v1/auth/session", token).await.0
}

async fn new_code(client: &Client, token: &str) -> String {
    let (status, body) = send(client, Method::Post, "/api/v1/devices/link-codes", token).await;
    assert_eq!(status, Status::Created, "{body}");
    body["code"].as_str().expect("código").to_owned()
}

async fn link(client: &Client, code: &str) -> (Status, Value) {
    let body = json!({ "code": code, "device_name": "Teléfono de Luis", "platform": "android" });
    let response = client
        .post("/api/v1/auth/link")
        .header(ContentType::JSON)
        .body(body.to_string())
        .dispatch()
        .await;
    let status = response.status();
    (status, response.into_json().await.unwrap_or(Value::Null))
}

#[sqlx::test]
async fn hardening_una_rafaga_de_logins_no_supera_el_limite(pool: PgPool) {
    let client = client(&pool).await;
    activated_business(&client, &pool, "ana@b.co").await;
    let wrong = login_body("ana@b.co", "clave-mala", "web");
    let (client, wrong) = (&client, &wrong);
    let statuses = join_all((0..12).map(|_| async move { login(client, wrong).await.0 })).await;
    let count = |status: Status| statuses.iter().filter(|found| **found == status).count();
    assert_eq!((count(Status::Unauthorized), count(Status::TooManyRequests)), (5, 7));
}

#[sqlx::test]
async fn hardening_seis_contrasenas_actuales_malas_responden_429(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let (status, linked) = link(&client, &new_code(&client, &owner).await).await;
    assert_eq!(status, Status::Created, "{linked}");
    let other_device = linked["token"].as_str().expect("token");
    let wrong = json!({ "current": "clave-mala", "new": "nueva-clave-2" });
    for _ in 0..5 {
        let (status, _) = send_json(&client, Method::Post, PASSWORD_PATH, &owner, &wrong).await;
        assert_eq!(status, Status::BadRequest);
    }
    let right = json!({ "current": PASSWORD, "new": "nueva-clave-2" });
    let (status, _) = send_json(&client, Method::Post, PASSWORD_PATH, &owner, &right).await;
    assert_eq!(status, Status::TooManyRequests);
    let (status, _) = send_json(&client, Method::Post, PASSWORD_PATH, other_device, &wrong).await;
    assert_eq!(
        status,
        Status::TooManyRequests,
        "el límite es del negocio, no del dispositivo"
    );
}

#[sqlx::test]
async fn hardening_cambiar_la_contrasena_expulsa_a_los_vinculados_y_anula_los_codigos(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let (status, linked) = link(&client, &new_code(&client, &owner).await).await;
    assert_eq!(status, Status::Created, "{linked}");
    let phone = linked["token"].as_str().expect("token");
    let open_code = new_code(&client, &owner).await;
    let change = json!({ "current": PASSWORD, "new": "nueva-clave-2" });
    let (status, _) = send_json(&client, Method::Post, PASSWORD_PATH, &owner, &change).await;
    assert_eq!(status, Status::NoContent);
    assert_eq!(session_status(&client, phone).await, Status::Unauthorized);
    assert_eq!(session_status(&client, &owner).await, Status::Ok);
    assert_eq!(link(&client, &open_code).await.0, Status::Conflict);
}

#[sqlx::test]
async fn hardening_restablecer_la_contrasena_cierra_todo_y_deja_entrar_con_la_temporal(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let reset = reset_password(&pool, " ANA@b.co ")
        .await
        .expect("restablecer")
        .expect("usuario");
    assert_eq!(reset.revoked_devices, 1);
    assert_eq!(session_status(&client, &owner).await, Status::Unauthorized);
    let old = login(&client, &login_body("ana@b.co", PASSWORD, "web")).await.0;
    assert_eq!(old, Status::Unauthorized);
    let temporary = login_body("ana@b.co", &reset.temporary_password, "web");
    assert_eq!(login(&client, &temporary).await.0, Status::Created);
    let missing = reset_password(&pool, "nadie@b.co").await.expect("restablecer");
    assert!(missing.is_none());
}

#[sqlx::test]
async fn hardening_mc_admin_revoca_un_dispositivo_y_libera_su_cupo(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, body) = activated_business(&client, &pool, "ana@b.co").await;
    let id = body["session"]["device"]["id"].as_str().expect("id");
    let id = DeviceId(id.parse().expect("uuid"));
    assert!(revoke_device(&pool, id).await.expect("revocar"));
    assert!(!revoke_device(&pool, id).await.expect("revocar"));
    assert!(!revoke_device(&pool, DeviceId::new()).await.expect("revocar"));
    assert_eq!(session_status(&client, &owner).await, Status::Unauthorized);
}
