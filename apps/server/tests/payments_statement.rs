#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::invoices::{assert_fields, set_created_at};
use support::payments::Fixture;

async fn seed(fx: &Fixture, pool: &PgPool) -> [String; 3] {
    let credit = fx.credit(json!(10)).await;
    let customer = fx.customer.clone();
    let cash = fx.sale(json!(3), "cash", Some(&customer)).await;
    let voided = fx.credit(json!(7)).await;
    set_created_at(pool, &credit, "2026-10-01T10:00:00.000Z").await;
    set_created_at(pool, &cash, "2026-10-02T10:00:00.000Z").await;
    set_created_at(pool, &voided, "2026-10-03T10:00:00.000Z").await;
    fx.paid(&credit, json!({ "amount": 4, "currency": "USD" })).await;
    fx.void(&voided).await;
    fx.sale(json!(1), "cash", None).await;
    [credit, cash, voided]
}

#[sqlx::test]
async fn payments_estado_de_cuenta_en_orden_cronologico_con_saldo_acumulado(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let [credit, cash, voided] = seed(&fx, &pool).await;
    let (status, statement) = fx.statement(&fx.customer).await;
    assert_eq!(status, Status::Ok, "{statement}");
    let entries = statement["entries"].as_array().expect("movimientos");
    let row = |e: &Value| {
        (
            e["kind"].clone(),
            e["invoice_id"].clone(),
            e["balance_usd_cents"].clone(),
            e["counts"].clone(),
        )
    };
    let expected = [
        (json!("invoice"), json!(credit), json!(1000), json!(true)),
        (json!("invoice"), json!(cash), json!(1000), json!(true)),
        (json!("invoice"), json!(voided), json!(1000), json!(false)),
        (json!("payment"), json!(credit), json!(600), json!(true)),
    ];
    assert_eq!(entries.iter().map(row).collect::<Vec<_>>(), expected);
    assert_fields(
        &entries[1],
        json!({ "charge_usd_cents": 300, "credit_usd_cents": 300, "payment_type": "cash" }),
    );
    assert_eq!(
        entries[3]["balance_usd_cents"],
        statement["customer"]["balance_usd_cents"]
    );
}

#[sqlx::test]
async fn payments_el_resumen_cuenta_solo_lo_vigente(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let [credit, _, _] = seed(&fx, &pool).await;
    let (_, statement) = fx.statement(&fx.customer).await;
    let expected = json!({
        "balance_usd_cents": 600, "credit_sales_usd_cents": 1000, "cash_sales_usd_cents": 300,
        "payments_usd_cents": 400, "invoices": 2, "pending_invoices": 1, "oldest_pending_at": "2026-10-01T10:00:00Z"
    });
    assert_fields(&statement["summary"], expected);
    let pending = &statement["pending_invoices"];
    assert_eq!(
        (pending[0]["id"].clone(), pending[0]["balance_usd_cents"].clone()),
        (json!(credit), json!(600))
    );
    assert_eq!(pending.as_array().expect("pendientes").len(), 1);
}

#[sqlx::test]
async fn payments_la_factura_va_antes_que_su_abono_si_comparten_fecha(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(5)).await;
    let paid = fx.paid(&invoice, json!({ "amount": 2, "currency": "USD" })).await;
    let date = "2026-10-01T10:00:00Z";
    set_created_at(&pool, &invoice, date).await;
    sqlx::query("UPDATE payments SET created_at = $1::TIMESTAMPTZ")
        .bind(date)
        .execute(&pool)
        .await
        .expect("fecha");
    let (_, statement) = fx.statement(&fx.customer).await;
    let kinds: Vec<(Value, Value)> = statement["entries"]
        .as_array()
        .expect("movimientos")
        .iter()
        .map(|e| (e["kind"].clone(), e["balance_usd_cents"].clone()))
        .collect();
    assert_eq!(kinds, [(json!("invoice"), json!(500)), (json!("payment"), json!(300))]);
    assert_eq!(paid["payment"]["amount_usd_cents"], 200);
}

#[sqlx::test]
async fn payments_estado_de_cuenta_404_si_el_cliente_no_existe(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    assert_eq!(
        fx.statement("0193c8a0-0000-7000-8000-000000000999").await.0,
        Status::NotFound
    );
}
