#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::send;
use support::invoices::{assert_fields, cash_sale, product, search, setup, sold};
use support::legacy::{backup, import};

async fn get(client: &rocket::local::asynchronous::Client, token: &str, path: &str) -> Value {
    send(client, Method::Get, path, token).await.1
}

#[sqlx::test]
async fn import_conserva_numeros_montos_saldos_y_stock_de_1x(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (status, summary) = import(&client, &token, &backup(true, ""), None).await;
    assert_eq!(status, Status::Created, "{summary}");
    let expected = json!({ "customers": 2, "products": 3, "invoices": 3, "invoice_items": 3, "payments": 2, "stock_movements": 8 });
    assert_eq!(summary, expected);
    let page = search(&client, &token, "").await.1;
    assert_fields(
        &page["totals"],
        json!({ "invoices": 2, "voided": 1, "total_usd_cents": 1435, "total_bs_cents": 52_380, "balance_usd_cents": 600 }),
    );
    let first = &page["items"][2];
    assert_fields(
        first,
        json!({ "number": 1, "rate": 36.5, "tax_percent": 16, "total_bs_cents": 15_878, "created_at": "2026-01-04T23:30:00Z" }),
    );
}

#[sqlx::test]
async fn import_recalcula_las_claves_de_busqueda_y_copia_la_configuracion(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    assert_eq!(
        import(&client, &token, &backup(true, ""), None).await.0,
        Status::Created
    );
    let jose = get(&client, &token, "/api/v1/customers?q=jose%20nunez").await;
    assert_fields(
        &jose["items"][0],
        json!({ "document": "V-12345678", "balance_usd_cents": 600 }),
    );
    let harina = get(&client, &token, "/api/v1/products/by-code?code=har-1").await;
    assert_fields(
        &harina,
        json!({ "name": "Harina PAN", "stock": 7, "price_usd_cents": 125 }),
    );
    let settings = get(&client, &token, "/api/v1/settings").await;
    assert_fields(
        &settings,
        json!({ "business_name": "Bodega Vieja", "iva_percent": 16, "display_currency": "VES", "low_stock_threshold": 3 }),
    );
}

#[sqlx::test]
async fn import_deduce_el_motivo_de_los_movimientos_y_continua_la_numeracion(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    import(&client, &token, &backup(true, ""), None).await;
    let feed = get(&client, &token, "/api/v1/stock-movements?limit=20").await;
    let rows: Vec<(String, Value, bool)> = feed["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|m| {
            (
                m["reason"].as_str().expect("motivo").to_owned(),
                m["note"].clone(),
                m["invoice_id"].is_string(),
            )
        })
        .collect();
    let count = |reason: &str| rows.iter().filter(|row| row.0 == reason).count();
    assert_eq!(
        [count("initial"), count("sale"), count("void"), count("adjustment")],
        [2, 3, 1, 2]
    );
    assert!(
        rows.iter()
            .filter(|row| row.0 == "sale" || row.0 == "void")
            .all(|row| row.2)
    );
    assert!(rows.iter().any(|row| row.1 == json!("Merma por humedad")));
}

#[sqlx::test]
async fn import_continua_la_numeracion_y_avisa_a_los_dispositivos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    import(&client, &token, &backup(true, ""), None).await;
    support::invoices::set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    assert_eq!(sold(&client, &token, &cash_sale(&pan, 1)).await["number"], 4);
    let event: String = sqlx::query_scalar("SELECT type FROM business_events WHERE type = 'data.imported'")
        .fetch_one(&pool)
        .await
        .expect("evento");
    assert_eq!(event, "data.imported");
}

#[sqlx::test]
async fn import_un_segundo_intento_sobre_un_negocio_con_datos_responde_409(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    assert_eq!(
        import(&client, &token, &backup(true, ""), None).await.0,
        Status::Created
    );
    assert_eq!(
        import(&client, &token, &backup(true, ""), None).await.0,
        Status::Conflict
    );
}
