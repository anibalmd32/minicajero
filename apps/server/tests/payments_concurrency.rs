#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::auth::{activated_business, send, send_json};
use support::keyed::{new_key, send_keyed};
use support::payments::Fixture;

#[sqlx::test]
async fn payments_dos_abonos_simultaneos_que_superan_el_saldo_registran_uno(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    let body = json!({ "amount": 6, "currency": "USD" });
    let (first, second) = rocket::tokio::join!(fx.pay(&invoice, body.clone()), fx.pay(&invoice, body.clone()));
    let mut statuses = [first.0, second.0];
    statuses.sort_by_key(|status| status.code);
    assert_eq!(statuses, [Status::Created, Status::Conflict]);
    assert_eq!(fx.balance().await, 400);
}

#[sqlx::test]
async fn payments_registran_eventos_con_los_saldos_y_se_reintentan_sin_duplicar(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    let (path, key) = (format!("/api/v1/invoices/{invoice}/payments"), new_key());
    let body = json!({ "amount": 4, "currency": "USD" });
    let first = send_keyed(&fx.client, Method::Post, &path, &fx.token, &key, Some(&body)).await;
    let again = send_keyed(&fx.client, Method::Post, &path, &fx.token, &key, Some(&body)).await;
    assert_eq!(
        (first.status, again.replayed, fx.balance().await),
        (Status::Created, true, 600)
    );
    let payment = first.body["payment"]["id"].as_str().expect("id").to_owned();
    fx.delete(&payment).await;
    let events: Vec<(String, serde_json::Value)> =
        sqlx::query_as("SELECT type, payload FROM business_events WHERE type LIKE 'payment.%' ORDER BY seq")
            .fetch_all(&pool)
            .await
            .expect("eventos");
    let summary: Vec<(&str, serde_json::Value)> = events
        .iter()
        .map(|(kind, p)| (kind.as_str(), p["customer_balance_usd_cents"].clone()))
        .collect();
    assert_eq!(
        summary,
        [("payment.created", json!(600)), ("payment.deleted", json!(1000))]
    );
}

#[sqlx::test]
async fn payments_el_negocio_b_no_ve_ni_cambia_abonos_de_a(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    let paid = fx.paid(&invoice, json!({ "amount": 4, "currency": "USD" })).await;
    let (token_b, _) = activated_business(&fx.client, &pool, "b@b.co").await;
    let body = json!({ "amount": 1, "currency": "USD" });
    let paths = [
        format!("/api/v1/invoices/{invoice}/payments"),
        format!("/api/v1/customers/{}/payments", fx.customer),
    ];
    for path in &paths {
        let status = send_json(&fx.client, Method::Post, path, &token_b, &body).await.0;
        assert_eq!(status, Status::NotFound);
    }
    let payment = format!("/api/v1/payments/{}", paid["payment"]["id"].as_str().expect("id"));
    let statement = format!("/api/v1/customers/{}/statement", fx.customer);
    for (method, path) in [(Method::Delete, payment), (Method::Get, statement)] {
        let status = send(&fx.client, method, &path, &token_b).await.0;
        assert_eq!(status, Status::NotFound);
    }
    assert_eq!(fx.balance().await, 600);
}
