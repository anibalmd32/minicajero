#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::events::{DeviceRevokedPayload, Event, EventBus, PendingEvents};
use minicajero_server::realtime::feed::{Feed, FeedItem};
use minicajero_server::repositories::businesses;
use minicajero_server::scope::{BusinessScope, DeviceId};
use rocket::http::{ContentType, Method, Status};
use serde_json::Value;
use sqlx::PgPool;

async fn post_raw(path: &str, content_type: Option<ContentType>) -> (Status, Value) {
    let client = support::client().await;
    let mut request = client.post(path.to_owned()).body("{}");
    if let Some(content_type) = content_type {
        request = request.header(content_type);
    }
    let response = request.dispatch().await;
    let status = response.status();
    (status, response.into_json().await.unwrap_or(Value::Null))
}

#[rocket::async_test]
async fn pendientes_activate_login_y_link_exigen_json() {
    for path in ["/api/v1/auth/activate", "/api/v1/auth/login", "/api/v1/auth/link"] {
        for content_type in [Some(ContentType::Plain), Some(ContentType::Form), None] {
            let (status, body) = post_raw(path, content_type).await;
            assert_eq!(status, Status::BadRequest, "{path}");
            assert_eq!(body["error"], "El cuerpo debe enviarse como application/json");
        }
    }
}

#[sqlx::test]
async fn pendientes_dos_codigos_simultaneos_del_mismo_dispositivo_no_dan_500(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let (token, _) = support::auth::activated_business(&client, &pool, "a@b.co").await;
    let path = "/api/v1/devices/link-codes";
    let (first, second) = rocket::tokio::join!(
        support::auth::send(&client, Method::Post, path, &token),
        support::auth::send(&client, Method::Post, path, &token)
    );
    assert_eq!((first.0, second.0), (Status::Created, Status::Created));
    let open: i64 = sqlx::query_scalar("SELECT count(*) FROM link_codes WHERE used_at IS NULL")
        .fetch_one(&pool)
        .await
        .expect("conteo");
    assert_eq!(open, 1);
}

#[sqlx::test]
async fn pendientes_el_negocio_nace_con_sus_contadores(pool: PgPool) {
    let mut conn = pool.acquire().await.expect("conexión");
    let id = businesses::insert(&mut conn, "Bodega", 5).await.expect("negocio");
    let counters: i64 = sqlx::query_scalar("SELECT count(*) FROM business_counters WHERE business_id = $1")
        .bind(id.0)
        .fetch_one(&pool)
        .await
        .expect("conteo");
    assert_eq!(counters, 1);
}

async fn emit(pool: &PgPool, scope: &BusinessScope) {
    let mut tx = pool.begin().await.expect("transacción");
    let mut pending = PendingEvents::lock(&mut tx, scope).await.expect("contador");
    let event = Event::DeviceRevoked(DeviceRevokedPayload { id: DeviceId::new() });
    pending.record(&mut tx, scope, event).await.expect("evento");
    pending
        .commit_and_publish(tx, &EventBus::default())
        .await
        .expect("commit");
}

async fn emit_unreadable(pool: &PgPool, scope: &BusinessScope) {
    sqlx::query(
        "WITH next AS (UPDATE business_counters SET event_seq = event_seq + 1 WHERE business_id = $1
                       RETURNING event_seq)
         INSERT INTO business_events (business_id, seq, type, payload) SELECT $1, event_seq, 'device.linked', '{}'
         FROM next",
    )
    .bind(scope.business_id().0)
    .execute(pool)
    .await
    .expect("evento ilegible");
}

#[sqlx::test]
async fn pendientes_un_evento_ilegible_en_el_rango_pide_resync(pool: PgPool) {
    let scope = support::business::create_business(&pool, "Bodega").await;
    emit(&pool, &scope).await;
    emit_unreadable(&pool, &scope).await;
    emit(&pool, &scope).await;
    let (_, items) = Feed::open(&pool, &EventBus::default(), scope, Some(1))
        .await
        .expect("feed");
    assert_eq!(items, vec![FeedItem::Ready(3), FeedItem::Resync(3)]);
    let (_, items) = Feed::open(&pool, &EventBus::default(), scope, Some(2))
        .await
        .expect("feed");
    assert_eq!(items.len(), 2);
    assert!(matches!(items.get(1), Some(FeedItem::Event(event)) if event.seq == 3));
}
