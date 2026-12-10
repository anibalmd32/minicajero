#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::invoices::set_created_at;
use support::payments::{Fixture, units, usd_to_bs};

async fn three_invoices(fx: &Fixture, pool: &PgPool) -> [String; 3] {
    let newest = fx.credit(json!(10)).await;
    let oldest = fx.credit(json!(20)).await;
    let middle = fx.credit(json!(5)).await;
    set_created_at(pool, &newest, "2026-10-03T12:00:00.000Z").await;
    set_created_at(pool, &oldest, "2026-10-01T12:00:00.000Z").await;
    set_created_at(pool, &middle, "2026-10-02T12:00:00.000Z").await;
    [newest, oldest, middle]
}

fn parts(result: &Value) -> Vec<(Value, Value, Value)> {
    let payments = result["payments"].as_array().expect("abonos");
    let part = |p: &Value| {
        (
            p["invoice_id"].clone(),
            p["amount_usd_cents"].clone(),
            p["invoice_settled"].clone(),
        )
    };
    payments.iter().map(part).collect()
}

#[sqlx::test]
async fn payments_global_reparte_de_la_mas_antigua_a_la_mas_reciente(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let [newest, oldest, middle] = three_invoices(&fx, &pool).await;
    fx.paid(&oldest, json!({ "amount": 5, "currency": "USD" })).await;
    let (status, result) = fx.pay_all(json!({ "amount": 22, "currency": "USD" })).await;
    assert_eq!(status, Status::Created, "{result}");
    let expected = [
        (json!(oldest), json!(1500), json!(true)),
        (json!(middle), json!(500), json!(true)),
        (json!(newest), json!(200), json!(false)),
    ];
    assert_eq!(parts(&result), expected);
    assert_eq!(
        (
            result["amount_usd_cents"].clone(),
            result["customer"]["balance_usd_cents"].clone()
        ),
        (json!(2200), json!(800))
    );
    assert_eq!(fx.invoice(&oldest).await["status"], "paid");
    assert_eq!(fx.invoice(&middle).await["status"], "paid");
    let last = fx.invoice(&newest).await;
    assert_eq!(
        (last["status"].clone(), last["balance_usd_cents"].clone()),
        (json!("pending"), json!(800))
    );
}

#[sqlx::test]
async fn payments_global_en_bs_la_suma_de_las_partes_es_exactamente_lo_recibido(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    three_invoices(&fx, &pool).await;
    let received = 73_013;
    let (_, result) = fx
        .pay_all(json!({ "amount": units(received), "currency": "VES" }))
        .await;
    let payments = result["payments"].as_array().expect("abonos");
    let sum = |field: &str| payments.iter().map(|p| p[field].as_i64().expect("monto")).sum::<i64>();
    assert_eq!(sum("amount_bs_cents"), received);
    assert_eq!(sum("amount_usd_cents"), 2000);
    assert!(payments.iter().all(|p| p["currency"] == "VES" && p["rate"] == 36.5));
}

#[sqlx::test]
async fn payments_global_saldar_todo_en_bs_con_redondeo_deja_el_saldo_en_cero(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    fx.set_rate(json!(36.5021)).await;
    three_invoices(&fx, &pool).await;
    let bs = usd_to_bs(3500, "36.5021") - 22;
    let (_, result) = fx.pay_all(json!({ "amount": units(bs), "currency": "VES" })).await;
    assert_eq!(result["customer"]["balance_usd_cents"], 0);
    assert!(
        result["payments"]
            .as_array()
            .expect("abonos")
            .iter()
            .all(|p| p["invoice_settled"] == true)
    );
}

#[sqlx::test]
async fn payments_global_exceso_sin_deuda_o_cliente_inexistente_fallan(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    three_invoices(&fx, &pool).await;
    let (status, error) = fx.pay_all(json!({ "amount": 35.01, "currency": "USD" })).await;
    assert_eq!(status, Status::Conflict);
    assert!(
        error["details"]["amount"]
            .as_str()
            .expect("detalle")
            .contains("$ 35,00")
    );
    assert_eq!(fx.balance().await, 3500);
    assert_eq!(
        fx.pay_all(json!({ "amount": 35, "currency": "USD" })).await.0,
        Status::Created
    );
    let (_, error) = fx.pay_all(json!({ "amount": 1, "currency": "USD" })).await;
    assert!(
        error["error"]
            .as_str()
            .expect("mensaje")
            .contains("no tiene saldo pendiente")
    );
    let path = "/api/v1/customers/0193c8a0-0000-7000-8000-000000000999/payments";
    let body = json!({ "amount": 1, "currency": "USD" });
    let (status, _) = support::auth::send_json(&fx.client, rocket::http::Method::Post, path, &fx.token, &body).await;
    assert_eq!(status, Status::NotFound);
}
