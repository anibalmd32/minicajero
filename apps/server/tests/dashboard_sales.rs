#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Method;
use serde_json::json;
use sqlx::PgPool;
use support::auth::send;
use support::dashboard::{Panel, cash};
use support::invoices::assert_fields;

async fn sell_sample_sales(panel: &Panel) {
    panel.rate(json!(40)).await;
    let pan = panel
        .product(json!({ "name": "Pan", "price_usd": 1, "stock": 100 }))
        .await;
    panel.sell(cash(&pan, 2), "2026-10-29T04:30:00.000Z").await;
    panel.sell(cash(&pan, 1), "2026-10-29T03:59:00.000Z").await;
    panel.rate(json!(50)).await;
    panel.sell(cash(&pan, 3), "2026-10-29T14:00:00.000Z").await;
    panel.sell(cash(&pan, 5), "2026-10-01T04:00:00.000Z").await;
    panel.sell(cash(&pan, 7), "2026-10-01T03:59:59.000Z").await;
    let voided = panel.sell(cash(&pan, 9), "2026-10-29T12:00:00.000Z").await;
    let path = format!("/api/v1/invoices/{voided}/void");
    send(&panel.client, Method::Post, &path, &panel.token).await;
}

#[sqlx::test]
async fn dashboard_primera_ejecucion_todo_en_cero_y_sin_tasa(pool: PgPool) {
    let result = Panel::new(&pool).await.dashboard().await;
    assert_fields(
        &result,
        json!({ "today": "2026-10-29", "month_start": "2026-10-01", "rate": null, "recent_invoices": [], "top_debtors": [] }),
    );
    let setup = json!({ "products": 0, "customers": 0, "invoices": 0, "business_configured": true, "has_rate": false });
    assert_eq!(result["setup"], setup);
    assert_eq!(
        result["sales_today"],
        json!({ "invoices": 0, "total_usd_cents": 0, "total_bs_cents": 0 })
    );
    let days = result["sales_recent_days"].as_array().expect("días");
    assert_eq!((days.len(), days[6]["date"].clone()), (7, json!("2026-10-29")));
    let receivables = json!({ "total_usd_cents": 0, "total_bs_cents": null, "debtors": 0, "pending_invoices": 0 });
    assert_eq!(result["receivables"], receivables);
}

#[sqlx::test]
async fn dashboard_ventas_de_hoy_y_del_mes_por_dia_de_caracas_sin_anuladas(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    sell_sample_sales(&panel).await;
    let result = panel.dashboard().await;
    let today = json!({ "invoices": 2, "total_usd_cents": 500, "total_bs_cents": 8_000 + 15_000 });
    assert_eq!(result["sales_today"], today);
    let month = json!({ "invoices": 4, "total_usd_cents": 1_100, "total_bs_cents": 8_000 + 4_000 + 15_000 + 25_000 });
    assert_eq!(result["sales_month"], month);
}

#[sqlx::test]
async fn dashboard_serie_de_ventas_recientes_y_facturas_recientes(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    sell_sample_sales(&panel).await;
    let result = panel.dashboard().await;
    let days = result["sales_recent_days"].as_array().expect("días");
    let day_28 = days.iter().find(|day| day["date"] == "2026-10-28").expect("día");
    assert_eq!(
        day_28,
        &json!({ "date": "2026-10-28", "invoices": 1, "total_usd_cents": 100, "total_bs_cents": 4_000 })
    );
    assert_fields(
        &days[6],
        json!({ "date": "2026-10-29", "invoices": 2, "total_usd_cents": 500 }),
    );
    let statuses: Vec<&str> = result["recent_invoices"]
        .as_array()
        .expect("facturas")
        .iter()
        .map(|invoice| invoice["status"].as_str().expect("estado"))
        .collect();
    assert_eq!(statuses, ["void", "paid", "paid", "paid", "paid", "paid"]);
}

#[sqlx::test]
async fn dashboard_una_venta_a_las_2330_de_caracas_cuenta_en_ese_dia(pool: PgPool) {
    let panel = Panel::new(&pool).await;
    panel.rate(json!(40)).await;
    let pan = panel
        .product(json!({ "name": "Pan", "price_usd": 1, "stock": 10 }))
        .await;
    panel.sell(cash(&pan, 1), "2026-10-29T03:30:00.000Z").await;
    let result = panel.dashboard().await;
    assert_eq!(result["sales_today"]["invoices"], 0);
    let days = result["sales_recent_days"].as_array().expect("días");
    assert_eq!(
        days[5],
        json!({ "date": "2026-10-28", "invoices": 1, "total_usd_cents": 100, "total_bs_cents": 4_000 })
    );
    assert!(result["last_event_seq"].as_i64().expect("seq") > 0);
}
