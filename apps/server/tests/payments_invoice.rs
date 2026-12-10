#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::json;
use sqlx::PgPool;
use support::invoices::assert_fields;
use support::payments::{Fixture, units, usd_to_bs};

#[sqlx::test]
async fn payments_abono_parcial_en_usd_guarda_ambos_montos_y_la_tasa(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    let result = fx
        .paid(&invoice, json!({ "amount": 4, "currency": "USD", "notes": "Efectivo" }))
        .await;
    let expected = json!({
        "invoice_id": invoice, "amount_usd_cents": 400, "amount_bs_cents": 14_600, "currency": "USD",
        "rate": 36.5, "notes": "Efectivo"
    });
    assert_fields(&result["payment"], expected);
    assert_fields(
        &result["invoice"],
        json!({ "status": "pending", "balance_usd_cents": 600 }),
    );
    assert_eq!(result["invoice"]["payments"].as_array().expect("abonos").len(), 1);
    assert_eq!(fx.balance().await, 600);
}

#[sqlx::test]
async fn payments_saldar_pasa_la_factura_a_pagada_y_no_admite_mas(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    fx.paid(&invoice, json!({ "amount": 4, "currency": "USD" })).await;
    let result = fx.paid(&invoice, json!({ "amount": 6, "currency": "USD" })).await;
    assert_fields(&result["invoice"], json!({ "status": "paid", "balance_usd_cents": 0 }));
    assert_eq!(fx.balance().await, 0);
    let (status, error) = fx.pay(&invoice, json!({ "amount": 1, "currency": "USD" })).await;
    assert_eq!(status, Status::Conflict);
    assert!(error["error"].as_str().expect("mensaje").contains("ya está pagada"));
}

#[sqlx::test]
async fn payments_exceso_409_con_el_saldo_disponible(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    fx.paid(&invoice, json!({ "amount": 7, "currency": "USD" })).await;
    let (status, error) = fx.pay(&invoice, json!({ "amount": 3.01, "currency": "USD" })).await;
    assert_eq!(status, Status::Conflict);
    let message = error["error"].as_str().expect("mensaje");
    assert!(message.contains("$ 3,00") && message.contains("Bs 109,50"), "{message}");
    assert!(error["details"]["amount"].as_str().expect("detalle").contains("$ 3,00"));
    let (_, bs) = fx.pay(&invoice, json!({ "amount": 200, "currency": "VES" })).await;
    assert!(
        bs["details"]["amount"]
            .as_str()
            .expect("detalle")
            .starts_with("Como máximo Bs 109,50")
    );
    assert_eq!(
        fx.invoice(&invoice).await["payments"].as_array().expect("abonos").len(),
        1
    );
}

#[sqlx::test]
async fn payments_abono_en_bs_convierte_con_la_tasa_vigente(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    fx.set_rate(json!(40)).await;
    let result = fx.paid(&invoice, json!({ "amount": 100, "currency": "VES" })).await;
    let expected = json!({ "amount_bs_cents": 10_000, "amount_usd_cents": 250, "currency": "VES", "rate": 40 });
    assert_fields(&result["payment"], expected);
    assert_eq!(result["invoice"]["balance_usd_cents"], 750);
}

#[sqlx::test]
async fn payments_bs_con_redondeo_de_un_centavo_salda_exacto(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    fx.set_rate(json!(36.5021)).await;
    let invoice = fx.credit(json!(10)).await;
    let below = usd_to_bs(1000, "36.5021") - 22;
    let result = fx
        .paid(&invoice, json!({ "amount": units(below), "currency": "VES" }))
        .await;
    assert_fields(
        &result["payment"],
        json!({ "amount_usd_cents": 1000, "amount_bs_cents": below }),
    );
    assert_eq!(result["invoice"]["status"], "paid");
    let other = fx.credit(json!(10)).await;
    let above = usd_to_bs(1000, "36.5021") + 22;
    let paid = fx
        .paid(&other, json!({ "amount": units(above), "currency": "VES" }))
        .await;
    assert_eq!(paid["invoice"]["status"], "paid");
    let third = fx.credit(json!(10)).await;
    let far = units(usd_to_bs(1002, "36.5021"));
    assert_eq!(
        fx.pay(&third, json!({ "amount": far, "currency": "VES" })).await.0,
        Status::Conflict
    );
}

#[sqlx::test]
async fn payments_usd_que_excede_por_un_centavo_y_bs_de_menos_de_un_centavo(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    assert_eq!(
        fx.pay(&invoice, json!({ "amount": 10.01, "currency": "USD" })).await.0,
        Status::Conflict
    );
    let (status, error) = fx.pay(&invoice, json!({ "amount": 0.01, "currency": "VES" })).await;
    assert_eq!(status, Status::BadRequest);
    assert!(
        error["details"]["amount"]
            .as_str()
            .expect("detalle")
            .contains("demasiado pequeño")
    );
}
