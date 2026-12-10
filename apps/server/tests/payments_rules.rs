#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::payments::Fixture;

fn message(error: &Value) -> String {
    error["error"].as_str().expect("mensaje").to_owned()
}

#[sqlx::test]
async fn payments_solo_facturas_fiadas_pendientes(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let cash = fx.sale(json!(10), "cash", None).await;
    let (_, error) = fx.pay(&cash, json!({ "amount": 1, "currency": "USD" })).await;
    assert!(message(&error).contains("contado"));
    let voided = fx.credit(json!(10)).await;
    fx.void(&voided).await;
    let (_, error) = fx.pay(&voided, json!({ "amount": 1, "currency": "USD" })).await;
    assert!(message(&error).contains("anulada"));
    let missing = "0193c8a0-0000-7000-8000-000000000999";
    assert_eq!(
        fx.pay(missing, json!({ "amount": 1, "currency": "USD" })).await.0,
        Status::NotFound
    );
}

#[sqlx::test]
async fn payments_409_si_la_tasa_cambio_respecto_a_la_que_vio_el_operador(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    let (status, error) = fx
        .pay(&invoice, json!({ "amount": 1, "currency": "USD", "expected_rate": 30 }))
        .await;
    assert_eq!(status, Status::Conflict);
    assert!(error["details"]["rate"].as_str().expect("detalle").contains("36,50"));
    let accepted = fx
        .paid(
            &invoice,
            json!({ "amount": 1, "currency": "USD", "expected_rate": 36.5 }),
        )
        .await;
    assert_eq!(accepted["invoice"]["balance_usd_cents"], 900);
}

#[sqlx::test]
async fn payments_acepta_usd_y_bs_y_compacta_la_nota(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(1000)).await;
    let result = fx.paid(&invoice, json!({ "amount": 10.5, "currency": "USD" })).await;
    assert_eq!(result["payment"]["amount_usd_cents"], 1050);
    let note = fx
        .paid(
            &invoice,
            json!({ "amount": 365.03, "currency": "VES", "notes": "  pago  móvil " }),
        )
        .await;
    assert_eq!(
        (
            note["payment"]["amount_bs_cents"].clone(),
            note["payment"]["notes"].clone()
        ),
        (json!(36_503), json!("pago móvil"))
    );
}

#[sqlx::test]
async fn payments_rechaza_cero_negativo_tres_decimales_texto_o_moneda_invalida(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    for amount in [json!(0), json!(-1), json!(1.005), json!("10")] {
        let (status, error) = fx.pay(&invoice, json!({ "amount": amount, "currency": "USD" })).await;
        assert_eq!(status, Status::BadRequest, "{amount}");
        assert!(error["details"]["amount"].is_string(), "{error}");
    }
    let (_, error) = fx.pay(&invoice, json!({ "amount": 1, "currency": "EUR" })).await;
    assert!(error["details"]["currency"].is_string());
}
