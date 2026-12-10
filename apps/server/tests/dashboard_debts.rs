#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Method;
use serde_json::json;
use sqlx::PgPool;
use support::auth::send_json;
use support::dashboard::{Panel, cash, credit};
use support::invoices::update_product;

async fn pay(panel: &Panel, invoice: &str, amount: i64) {
    let path = format!("/api/v1/invoices/{invoice}/payments");
    send_json(
        &panel.client,
        Method::Post,
        &path,
        &panel.token,
        &json!({ "amount": amount, "currency": "USD" }),
    )
    .await;
}

async fn create_debts(panel: &Panel) -> (String, String) {
    panel.rate(json!(40)).await;
    let queso = panel
        .product(json!({ "name": "Queso", "price_usd": 10, "stock": 100 }))
        .await;
    let (ana, luis, eva) = (
        panel.customer("10000001", "Ana").await,
        panel.customer("10000002", "Luis").await,
        panel.customer("10000003", "Eva").await,
    );
    let ana_first = panel.sell(credit(&ana, &queso, 2), "2026-10-20T15:00:00.000Z").await;
    panel.sell(credit(&ana, &queso, 1), "2026-10-25T15:00:00.000Z").await;
    panel.sell(credit(&luis, &queso, 4), "2026-10-26T15:00:00.000Z").await;
    let eva_debt = panel.sell(credit(&eva, &queso, 1), "2026-10-27T15:00:00.000Z").await;
    pay(panel, &ana_first, 5).await;
    pay(panel, &eva_debt, 10).await;
    panel.rate(json!(50)).await;
    (ana, luis)
}

#[sqlx::test]
async fn dashboard_por_cobrar_con_saldo_en_usd_y_su_bs_a_la_tasa_vigente(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    create_debts(&panel).await;
    let expected = json!({ "total_usd_cents": 6_500, "total_bs_cents": 325_000, "debtors": 2, "pending_invoices": 3 });
    assert_eq!(panel.dashboard().await["receivables"], expected);
}

#[sqlx::test]
async fn dashboard_top_deudores_ordenados_por_saldo(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    let (ana, luis) = create_debts(&panel).await;
    let expected = json!([
        { "id": luis, "name": "Luis Pérez", "document": "V-10000002", "balance_usd_cents": 4_000,
          "balance_bs_cents": 200_000, "pending_invoices": 1, "oldest_pending_at": "2026-10-26T15:00:00Z" },
        { "id": ana, "name": "Ana Pérez", "document": "V-10000001", "balance_usd_cents": 2_500,
          "balance_bs_cents": 125_000, "pending_invoices": 2, "oldest_pending_at": "2026-10-20T15:00:00Z" }
    ]);
    assert_eq!(panel.dashboard().await["top_debtors"], expected);
}

#[sqlx::test]
async fn dashboard_stock_bajo_solo_de_productos_activos_segun_el_umbral(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    support::invoices::set_settings(&panel.client, &panel.token, json!({ "low_stock_threshold": 3 })).await;
    for (name, stock) in [("A", 0), ("B", 3), ("C", 4)] {
        panel
            .product(json!({ "name": name, "price_usd": 1, "stock": stock }))
            .await;
    }
    let inactive = panel.product(json!({ "name": "D", "price_usd": 1, "stock": 1 })).await;
    update_product(
        &panel.client,
        &panel.token,
        &inactive,
        json!({ "name": "D", "price_usd": 1, "active": false }),
    )
    .await;
    let result = panel.dashboard().await;
    assert_eq!(
        result["stock"],
        json!({ "threshold": 3, "low_stock": 2, "out_of_stock": 1 })
    );
    assert_eq!(
        (result["setup"]["products"].clone(), result["setup"]["has_rate"].clone()),
        (json!(4), json!(false))
    );
}

#[sqlx::test]
async fn dashboard_limita_facturas_recientes_y_deudores(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    panel.rate(json!(40)).await;
    let pan = panel
        .product(json!({ "name": "Pan", "price_usd": 1, "stock": 1_000 }))
        .await;
    for index in 0..7 {
        let id = panel
            .customer(&(20_000_000 + index).to_string(), &format!("Cliente {index}"))
            .await;
        panel
            .sell(credit(&id, &pan, index + 1), "2026-10-29T12:00:00.000Z")
            .await;
    }
    for _ in 0..3 {
        panel.sell(cash(&pan, 1), "2026-10-29T13:00:00.000Z").await;
    }
    let result = panel.dashboard().await;
    let recent = result["recent_invoices"].as_array().expect("facturas");
    assert_eq!((recent.len(), recent[0]["number"].clone()), (8, json!(10)));
    let balances: Vec<i64> = result["top_debtors"]
        .as_array()
        .expect("deudores")
        .iter()
        .map(|d| d["balance_usd_cents"].as_i64().expect("saldo"))
        .collect();
    assert_eq!(balances, [700, 600, 500, 400, 300]);
    assert_eq!(result["receivables"]["debtors"], 7);
}

#[sqlx::test]
async fn dashboard_el_negocio_b_no_ve_cifras_de_a(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    create_debts(&panel).await;
    let other = Panel::with_client(
        &pool,
        support::client_with(support::test_rocket(pool.clone())).await,
        "b@b.co",
    )
    .await;
    let result = other.dashboard().await;
    assert_eq!(result["receivables"]["total_usd_cents"], 0);
    assert_eq!(
        (result["setup"]["invoices"].clone(), result["recent_invoices"].clone()),
        (json!(0), json!([]))
    );
}
