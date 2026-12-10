#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::json;
use sqlx::PgPool;
use support::products::{created, harina, list, names, setup};

async fn four_products(client: &Client, token: &str) {
    for (name, stock, active) in [("A", 2, true), ("B", 5, true), ("C", 6, true), ("D", 0, false)] {
        let body = json!({ "name": name, "price_usd": 1, "stock": stock, "active": active });
        created(client, token, body).await;
    }
}

#[sqlx::test]
async fn products_filtros_active_y_stock_bajo(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    four_products(&client, &token).await;
    let cases: [(&str, &[&str]); 7] = [
        ("active=1", &["A", "B", "C"]),
        ("active=0", &["D"]),
        ("low_stock=1", &["A", "B", "D"]),
        ("low_stock=1&active=true", &["A", "B"]),
        ("out_of_stock=1", &["D"]),
        ("out_of_stock=1&active=1", &[]),
        ("out_of_stock=1&low_stock=1", &["D"]),
    ];
    for (filter, expected) in cases {
        assert_eq!(names(&client, &token, filter).await, expected, "{filter}");
    }
}

#[sqlx::test]
async fn products_el_umbral_de_la_configuracion_y_la_paginacion(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    four_products(&client, &token).await;
    assert_eq!(list(&client, &token, "").await.1["low_stock_threshold"], 5);
    let threshold = json!({ "low_stock_threshold": 2 });
    support::auth::send_json(&client, Method::Put, "/api/v1/settings", &token, &threshold).await;
    assert_eq!(names(&client, &token, "low_stock=1").await, ["A", "D"]);
    assert_eq!(list(&client, &token, "q=c").await.1["items"][0]["low_stock"], false);
    let (_, second) = list(&client, &token, "limit=2&offset=2").await;
    assert_eq!(second["total"], 4);
    assert_eq!(names(&client, &token, "limit=2&offset=2").await, ["C", "D"]);
}

#[sqlx::test]
async fn products_rechaza_parametros_invalidos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    created(&client, &token, harina()).await;
    let long = format!("q={}", "x".repeat(101));
    for filter in ["active=si", "low_stock=2", "out_of_stock=x", &long] {
        assert_eq!(list(&client, &token, filter).await.0, Status::BadRequest, "{filter}");
    }
}
