#![allow(clippy::expect_used, dead_code)]

mod support;

use std::time::Duration;

use minicajero_server::events::{EventBus, PendingEvents};
use minicajero_server::models::StockReason;
use minicajero_server::scope::{BusinessId, BusinessScope, ProductId};
use minicajero_server::services::stock::{StockDelta, apply_deltas};
use rocket::http::{Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::auth::send;
use support::customers::{create, juan, with};
use support::stock::{feed, product_with_stock};

const FORBIDDEN: &str = "Contiene caracteres no permitidos";

fn discount(product: ProductId) -> Vec<StockDelta> {
    vec![StockDelta {
        product_id: product,
        delta: -1,
        reason: StockReason::Sale,
        note: None,
        invoice_id: None,
    }]
}

async fn scope_of_products(pool: &PgPool) -> BusinessScope {
    let business: uuid::Uuid = sqlx::query_scalar("SELECT business_id FROM products LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("negocio");
    BusinessScope::system(BusinessId(business))
}

async fn discount_now(pool: &PgPool, scope: &BusinessScope, product: ProductId) {
    let mut tx = pool.begin().await.expect("transacción");
    let mut pending = PendingEvents::lock(&mut tx, scope).await.expect("contador");
    apply_deltas(&mut tx, &mut pending, scope, discount(product))
        .await
        .expect("movimiento");
    pending
        .commit_and_publish(tx, &EventBus::default())
        .await
        .expect("commit");
}

#[sqlx::test]
async fn hardening_un_texto_con_el_caracter_nulo_responde_400_y_no_500(pool: PgPool) {
    let (client, token) = support::customers::setup(&pool).await;
    let (status, body) = create(&client, &token, with(juan(), json!({ "first_name": "Ana\u{0}" }))).await;
    assert_eq!(status, Status::BadRequest, "{body}");
    assert_eq!(body["details"]["first_name"], FORBIDDEN);
    for path in ["/api/v1/products?q=%00", "/api/v1/customers?q=a%00b"] {
        let (status, body) = send(&client, Method::Get, path, &token).await;
        assert_eq!(status, Status::BadRequest, "{path}: {body}");
        assert_eq!(body["details"]["q"], FORBIDDEN);
    }
}

#[sqlx::test]
async fn hardening_un_rif_con_bom_responde_400_o_se_normaliza_y_nunca_500(pool: PgPool) {
    let (client, token) = support::customers::setup(&pool).await;
    let rif = |number: &str| with(juan(), json!({ "doc_type": "J", "doc_number": number }));
    let (status, body) = create(&client, &token, rif("123456\u{FEFF}-")).await;
    assert_eq!(status, Status::BadRequest, "{body}");
    assert!(body["details"]["doc_number"].is_string());
    let (status, body) = create(&client, &token, rif("J-1234\u{FEFF}567-8")).await;
    assert_eq!(status, Status::Created, "{body}");
    assert_eq!(body["doc_number"], "012345678");
}

#[sqlx::test]
async fn hardening_el_historial_sigue_el_orden_en_que_se_aplican_los_movimientos(pool: PgPool) {
    let (client, token) = support::products::setup(&pool).await;
    let product = product_with_stock(&client, &token, "Pan", 10).await;
    let id = ProductId(product["id"].as_str().expect("id").parse().expect("uuid"));
    let scope = scope_of_products(&pool).await;
    let mut early = pool.begin().await.expect("transacción");
    sqlx::query("SELECT now()").execute(&mut *early).await.expect("inicio");
    rocket::tokio::time::sleep(Duration::from_millis(20)).await;
    discount_now(&pool, &scope, id).await;
    let mut pending = PendingEvents::lock(&mut early, &scope).await.expect("contador");
    apply_deltas(&mut early, &mut pending, &scope, discount(id))
        .await
        .expect("movimiento");
    pending
        .commit_and_publish(early, &EventBus::default())
        .await
        .expect("commit");
    let (status, page) = feed(&client, &token, "limit=2").await;
    assert_eq!(status, Status::Ok, "{page}");
    let after: Vec<i64> = page["items"]
        .as_array()
        .expect("movimientos")
        .iter()
        .filter_map(|item| item["stock_after"].as_i64())
        .collect();
    assert_eq!(after, [8, 9], "el movimiento aplicado al final va primero");
}
