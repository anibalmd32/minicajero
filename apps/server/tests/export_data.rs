#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_domain::dates::parse_instant;
use minicajero_server::services::export::export_filename;
use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{activated_business, bearer, send};
use support::invoices::{credit_sale, customer, id_of, product, set_rate, setup, sold};

async fn seed(client: &Client, token: &str, doc: &str) -> String {
    set_rate(client, token, json!(40)).await;
    let ana = customer(client, token, doc, "Ana", "Pérez").await;
    let pan = product(client, token, json!({ "name": "Pan", "price_usd": 1, "stock": 10 })).await;
    let invoice = sold(client, token, &credit_sale(&ana, &pan, 3)).await;
    let path = format!("/api/v1/invoices/{}/payments", id_of(&invoice));
    support::auth::send_json(
        client,
        Method::Post,
        &path,
        token,
        &json!({ "amount": 1, "currency": "USD" }),
    )
    .await;
    id_of(&invoice)
}

async fn export(client: &Client, token: &str) -> (Status, Option<String>, String) {
    let response = client.get("/api/v1/export").header(bearer(token)).dispatch().await;
    let disposition = response.headers().get_one("Content-Disposition").map(str::to_owned);
    (
        response.status(),
        disposition,
        response.into_string().await.unwrap_or_default(),
    )
}

#[sqlx::test]
async fn export_el_archivo_tiene_todas_las_filas_del_negocio_y_ninguna_de_otro(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let invoice_a = seed(&client, &token_a, "12345678").await;
    let (token_b, _) = activated_business(&client, &pool, "b@b.co").await;
    let invoice_b = seed(&client, &token_b, "87654321").await;
    let (status, disposition, body) = export(&client, &token_a).await;
    assert_eq!(status, Status::Ok);
    let disposition = disposition.expect("adjunto");
    assert!(
        disposition.starts_with("attachment; filename=\"minicajero-bodega-la-esquina-"),
        "{disposition}"
    );
    let file: Value = serde_json::from_str(&body).expect("JSON válido");
    assert_eq!(
        (file["format"].clone(), file["version"].clone()),
        (json!("minicajero-export"), json!(1))
    );
    let count = |key: &str| file[key].as_array().expect("lista").len();
    let counts = [
        count("customers"),
        count("products"),
        count("invoices"),
        count("payments"),
        count("stock_movements"),
    ];
    assert_eq!(counts, [1, 1, 1, 1, 2]);
    assert_eq!(file["invoices"][0]["id"], json!(invoice_a));
    assert_eq!(file["invoices"][0]["items"].as_array().expect("líneas").len(), 1);
    assert!(!body.contains(&invoice_b) && !body.contains("87654321"));
}

#[sqlx::test]
async fn export_no_contiene_hashes_tokens_ni_correos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    seed(&client, &token, "12345678").await;
    let (_, _, body) = export(&client, &token).await;
    for secret in [
        "password_hash",
        "token_hash",
        "key_hash",
        "code_hash",
        "a@b.co",
        "first_name_key",
        "search_text",
    ] {
        assert!(!body.contains(secret), "{secret}");
    }
}

#[sqlx::test]
async fn export_una_exportacion_por_minuto_y_negocio(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    assert_eq!(export(&client, &token_a).await.0, Status::Ok);
    let (status, _, _) = export(&client, &token_a).await;
    assert_eq!(status, Status::TooManyRequests);
    let (token_b, _) = activated_business(&client, &pool, "b@b.co").await;
    assert_eq!(export(&client, &token_b).await.0, Status::Ok);
    assert_eq!(
        send(&client, Method::Get, "/api/v1/export", "sin-token").await.0,
        Status::Unauthorized
    );
}

#[test]
fn export_nombre_del_archivo_con_el_negocio_y_el_dia_local() {
    let now = parse_instant("2026-10-29T03:30:00Z").expect("fecha");
    assert_eq!(
        export_filename("Bodega «La Esquina» C.A.", now),
        "minicajero-bodega-la-esquina-c-a-2026-10-28.json"
    );
    assert_eq!(export_filename("ñ", now), "minicajero-negocio-2026-10-28.json");
}
