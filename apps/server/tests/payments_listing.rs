#![allow(clippy::expect_used, dead_code)]

mod support;

use serde_json::json;
use sqlx::PgPool;
use support::invoices::{assert_fields, search, set_settings};
use support::payments::{Fixture, units};

#[sqlx::test]
async fn payments_el_listado_suma_abonos_y_cobrado_como_1x(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    fx.set_rate(json!(40)).await;
    let customer = fx.customer.clone();
    fx.sale(json!(1), "cash", None).await;
    let second = fx.credit(json!(1)).await;
    fx.credit(json!(1)).await;
    let fourth = fx.sale(json!(1), "cash", Some(&customer)).await;
    fx.void(&fourth).await;
    fx.paid(&second, json!({ "amount": 0.4, "currency": "USD" })).await;
    let (_, page) = search(&fx.client, &fx.token, "").await;
    let found = page["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|i| i["id"] == json!(second))
        .cloned();
    let expected = json!({ "payments_usd_cents": 40, "payments_bs_cents": 1600, "balance_usd_cents": 60 });
    assert_fields(&found.expect("factura"), expected);
    let totals = json!({ "invoices": 3, "voided": 1, "payments_usd_cents": 40, "collected_usd_cents": 140, "balance_usd_cents": 160 });
    assert_fields(&page["totals"], totals);
    let credit = search(&fx.client, &fx.token, "payment_type=credit").await.1["totals"].clone();
    assert_fields(&credit, json!({ "payments_usd_cents": 40, "collected_usd_cents": 40 }));
}

#[sqlx::test]
async fn payments_anular_una_fiada_con_abonos_conserva_los_abonos_e_indica_el_reintegro(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    fx.set_rate(json!(40)).await;
    let invoice = fx.credit(json!(10)).await;
    fx.paid(&invoice, json!({ "amount": 3.5, "currency": "USD" })).await;
    assert_eq!(fx.balance().await, 650);
    let path = format!("/api/v1/invoices/{invoice}/void");
    let (_, voided) = support::auth::send(&fx.client, rocket::http::Method::Post, &path, &fx.token).await;
    let expected = json!({
        "status": "void", "payments_usd_cents": 350, "payments_bs_cents": 14_000, "balance_usd_cents": 0,
        "refund_usd_cents": 350, "refund_bs_cents": 14_000,
        "warning": "La factura #1 tenía abonos por $ 3,50 (Bs 140,00). Los abonos quedan registrados y no se reintegran automáticamente: devuélvelos al cliente si corresponde."
    });
    assert_fields(&voided, expected);
    assert_eq!(voided["payments"].as_array().expect("abonos").len(), 1);
    assert_eq!(fx.balance().await, 0);
}

#[sqlx::test]
async fn payments_el_reintegro_suma_los_bs_recibidos_y_sigue_la_moneda_principal(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    fx.set_rate(json!(40)).await;
    set_settings(&fx.client, &fx.token, json!({ "display_currency": "VES" })).await;
    let invoice = fx.credit(json!(500)).await;
    fx.set_rate(json!(36.54)).await;
    fx.paid(&invoice, json!({ "amount": units(3654), "currency": "VES" }))
        .await;
    fx.set_rate(json!(41)).await;
    fx.paid(&invoice, json!({ "amount": 30, "currency": "USD" })).await;
    let path = format!("/api/v1/invoices/{invoice}/void");
    let (_, voided) = support::auth::send(&fx.client, rocket::http::Method::Post, &path, &fx.token).await;
    assert_fields(
        &voided,
        json!({ "refund_usd_cents": 3100, "refund_bs_cents": 3654 + 123_000 }),
    );
    let warning = voided["warning"].as_str().expect("aviso");
    assert!(
        warning.starts_with("La factura #1 tenía abonos por Bs 1.266,54 ($ 31,00). "),
        "{warning}"
    );
}
