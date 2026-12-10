#![allow(clippy::expect_used, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::db;
use minicajero_server::errors::ApiError;
use minicajero_server::events::{self, DeviceRevokedPayload, Event};
use minicajero_server::guards::device_session::DeviceSession;
use minicajero_server::idempotency::{self, IdempotencyHeader, IdempotentResponse};
use minicajero_server::scope::DeviceId;
use rocket::http::{ContentType, Header, Status};
use rocket::local::asynchronous::Client;
use rocket::serde::json::{Json, Value};
use rocket::{State, post, routes};
use serde_json::json;
use sqlx::PgPool;

#[post("/notas", data = "<body>")]
async fn create_note(
    pool: &State<PgPool>,
    session: DeviceSession,
    header: IdempotencyHeader,
    body: Json<Value>,
) -> Result<IdempotentResponse, ApiError> {
    let (key, scope) = (header.request(&body), *session.scope());
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, &scope, key.as_ref()).await? {
        return Ok(replayed);
    }
    let event = Event::DeviceRevoked(DeviceRevokedPayload { id: DeviceId::new() });
    let recorded = events::record(&mut tx, &scope, event).await?;
    rocket::tokio::time::sleep(Duration::from_millis(150)).await;
    let created = json!({ "seq": recorded.seq, "text": body["text"] });
    let response = idempotency::finish(&mut tx, &scope, key.as_ref(), Status::Created, &created).await?;
    db::commit(tx).await?;
    Ok(response)
}

async fn setup(pool: &PgPool) -> (Client, String) {
    let rocket = support::test_rocket(pool.clone()).mount("/api/v1/pruebas", routes![create_note]);
    let client = support::client_with(rocket).await;
    let (token, _) = support::auth::activated_business(&client, pool, "a@b.co").await;
    (client, token)
}

async fn post_note(client: &Client, token: &str, key: &str, text: &str) -> (Status, Value, bool) {
    let response = client
        .post("/api/v1/pruebas/notas")
        .header(support::auth::bearer(token))
        .header(Header::new("Idempotency-Key", key.to_owned()))
        .header(ContentType::JSON)
        .body(json!({ "text": text }).to_string())
        .dispatch()
        .await;
    let (status, replayed) = (
        response.status(),
        response.headers().get_one("Idempotent-Replayed").is_some(),
    );
    (status, response.into_json().await.unwrap_or(Value::Null), replayed)
}

async fn notes(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM business_events WHERE seq > 1")
        .fetch_one(pool)
        .await
        .expect("conteo")
}

const KEY: &str = "01938a1e-4b7c-7d00-8000-000000000001";

#[sqlx::test]
async fn idempotency_dos_post_identicos_crean_un_recurso_y_responden_lo_mismo(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (status, first, replayed) = post_note(&client, &token, KEY, "hola").await;
    assert_eq!((status, replayed), (Status::Created, false));
    let (status, second, replayed) = post_note(&client, &token, KEY, "hola").await;
    assert_eq!((status, replayed), (Status::Created, true));
    assert_eq!(first, second);
    assert_eq!(notes(&pool).await, 1);
}

#[sqlx::test]
async fn idempotency_dos_post_simultaneos_crean_un_solo_recurso(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (first, second) = rocket::tokio::join!(
        post_note(&client, &token, KEY, "hola"),
        post_note(&client, &token, KEY, "hola")
    );
    let mut statuses = [first.0.code, second.0.code];
    statuses.sort_unstable();
    assert!(statuses == [201, 201] || statuses == [201, 409], "{statuses:?}");
    assert_eq!(notes(&pool).await, 1);
}

#[sqlx::test]
async fn idempotency_la_misma_clave_con_otro_cuerpo_responde_409(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    post_note(&client, &token, KEY, "hola").await;
    let (status, body, _) = post_note(&client, &token, KEY, "adiós").await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(body["error"], "Esta Idempotency-Key ya se usó con otros datos");
    let (status, body, _) = post_note(&client, &token, "no-es-uuid", "hola").await;
    assert_eq!(
        (status, body["error"].clone()),
        (Status::BadRequest, "Idempotency-Key debe ser un UUID".into())
    );
}

#[sqlx::test]
async fn idempotency_las_claves_son_por_negocio(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    let (_, from_a, _) = post_note(&client, &token_a, KEY, "hola").await;
    let (status, from_b, replayed) = post_note(&client, &token_b, KEY, "hola").await;
    assert_eq!((status, replayed), (Status::Created, false));
    assert_eq!((from_a["seq"].clone(), from_b["seq"].clone()), (2.into(), 2.into()));
    assert_eq!(notes(&pool).await, 2);
}

#[sqlx::test]
async fn idempotency_revocar_un_dispositivo_dos_veces_con_la_misma_clave(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let body = support::auth::login_body("a@b.co", support::auth::PASSWORD, "android");
    let (_, phone) = support::auth::login(&client, &body).await;
    let path = format!(
        "/api/v1/devices/{}",
        phone["session"]["device"]["id"].as_str().expect("id")
    );
    for _ in 0..2 {
        let response = client
            .delete(path.clone())
            .header(support::auth::bearer(&token))
            .header(Header::new("Idempotency-Key", KEY))
            .dispatch()
            .await;
        assert_eq!(response.status(), Status::NoContent);
    }
}
