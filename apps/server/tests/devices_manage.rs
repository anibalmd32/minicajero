#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{PASSWORD, activated_business, login, login_body, send, send_json};

async fn client(pool: &PgPool) -> Client {
    support::client_with(support::test_rocket(pool.clone())).await
}

async fn second_device(client: &Client, email: &str) -> (String, String) {
    let (status, body) = login(client, &login_body(email, PASSWORD, "android")).await;
    assert_eq!(status, Status::Created);
    let token = body["token"].as_str().expect("token").to_owned();
    let id = body["session"]["device"]["id"].as_str().expect("id").to_owned();
    (token, id)
}

#[sqlx::test]
async fn devices_listar_renombrar_y_revocar(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, _) = activated_business(&client, &pool, "ana@b.co").await;
    let (phone, phone_id) = second_device(&client, "ana@b.co").await;
    let (status, list) = send(&client, Method::Get, "/api/v1/devices", &owner).await;
    assert_eq!(status, Status::Ok);
    let list = list.as_array().expect("lista").clone();
    assert_eq!(list.len(), 2);
    assert_eq!(list.iter().filter(|device| device["current"] == true).count(), 1);
    let path = format!("/api/v1/devices/{phone_id}");
    let (status, renamed) = send_json(&client, Method::Patch, &path, &owner, &json!({ "name": "  Caja 2 " })).await;
    assert_eq!((status, renamed["name"].clone()), (Status::Ok, Value::from("Caja 2")));
    assert_eq!(send(&client, Method::Delete, &path, &owner).await.0, Status::NoContent);
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", &phone).await.0,
        Status::Unauthorized
    );
    assert_eq!(
        send(&client, Method::Get, "/api/v1/devices", &owner)
            .await
            .1
            .as_array()
            .map(Vec::len),
        Some(1)
    );
}

#[sqlx::test]
async fn devices_no_se_revoca_el_propio_por_este_endpoint(pool: PgPool) {
    let client = client(&pool).await;
    let (owner, activated) = activated_business(&client, &pool, "ana@b.co").await;
    let own_id = activated["session"]["device"]["id"].as_str().expect("id");
    let (status, _) = send(&client, Method::Delete, &format!("/api/v1/devices/{own_id}"), &owner).await;
    assert_eq!(status, Status::Conflict);
    let (status, body) = send_json(
        &client,
        Method::Patch,
        &format!("/api/v1/devices/{own_id}"),
        &owner,
        &json!({}),
    )
    .await;
    assert_eq!(
        (status, body["details"]["name"].is_string()),
        (Status::BadRequest, true)
    );
}

fn device_ids(list: &Value) -> Vec<&str> {
    let devices = list.as_array().expect("lista");
    devices.iter().filter_map(|device| device["id"].as_str()).collect()
}

#[sqlx::test]
async fn devices_aislamiento_b_no_ve_ni_cambia_los_dispositivos_de_a(pool: PgPool) {
    let client = client(&pool).await;
    let (token_a, _) = activated_business(&client, &pool, "a@b.co").await;
    let (phone_a, phone_a_id) = second_device(&client, "a@b.co").await;
    let (token_b, _) = activated_business(&client, &pool, "b@b.co").await;
    let (_, list_b) = send(&client, Method::Get, "/api/v1/devices", &token_b).await;
    let ids_b = device_ids(&list_b);
    assert!(!ids_b.contains(&phone_a_id.as_str()));
    assert_eq!(ids_b.len(), 1);
    let path = format!("/api/v1/devices/{phone_a_id}");
    let (status, _) = send_json(&client, Method::Patch, &path, &token_b, &json!({ "name": "Robado" })).await;
    assert_eq!(status, Status::NotFound);
    assert_eq!(send(&client, Method::Delete, &path, &token_b).await.0, Status::NotFound);
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", &phone_a).await.0,
        Status::Ok
    );
    let (_, list_a) = send(&client, Method::Get, "/api/v1/devices", &token_a).await;
    assert!(
        list_a
            .as_array()
            .expect("lista")
            .iter()
            .all(|device| device["name"] != "Robado")
    );
}

#[sqlx::test]
async fn devices_las_rutas_exigen_sesion(pool: PgPool) {
    let client = client(&pool).await;
    for (method, path) in [
        (Method::Get, "/api/v1/devices"),
        (Method::Post, "/api/v1/devices/link-codes"),
        (Method::Delete, "/api/v1/devices/01900000-0000-7000-8000-000000000000"),
    ] {
        assert_eq!(
            send(&client, method, path, "sin-token").await.0,
            Status::Unauthorized,
            "{path}"
        );
    }
}
