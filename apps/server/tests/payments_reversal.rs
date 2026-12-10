#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::send;
use support::payments::Fixture;

fn id_of_payment(result: &Value) -> String {
    result["payment"]["id"].as_str().expect("id").to_owned()
}

#[sqlx::test]
async fn payments_eliminar_el_abono_devuelve_la_factura_a_pendiente(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    fx.paid(&invoice, json!({ "amount": 4, "currency": "USD" })).await;
    let last = fx.paid(&invoice, json!({ "amount": 6, "currency": "USD" })).await;
    let (status, reverted) = fx.delete(&id_of_payment(&last)).await;
    assert_eq!(status, Status::Ok, "{reverted}");
    assert_eq!(
        (reverted["status"].clone(), reverted["balance_usd_cents"].clone()),
        (json!("pending"), json!(600))
    );
    assert_eq!(reverted["payments"].as_array().expect("abonos").len(), 1);
    assert_eq!(fx.balance().await, 600);
}

#[sqlx::test]
async fn payments_revertir_un_abono_parcial_mantiene_la_factura_pendiente(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let invoice = fx.credit(json!(10)).await;
    let paid = fx.paid(&invoice, json!({ "amount": 4, "currency": "USD" })).await;
    let (_, reverted) = fx.delete(&id_of_payment(&paid)).await;
    assert_eq!(
        (reverted["status"].clone(), reverted["balance_usd_cents"].clone()),
        (json!("pending"), json!(1000))
    );
}

#[sqlx::test]
async fn payments_reversion_404_si_no_existe_y_409_si_la_factura_esta_anulada(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    assert_eq!(
        fx.delete("0193c8a0-0000-7000-8000-000000000999").await.0,
        Status::NotFound
    );
    let invoice = fx.credit(json!(10)).await;
    let paid = fx.paid(&invoice, json!({ "amount": 4, "currency": "USD" })).await;
    fx.void(&invoice).await;
    assert_eq!(fx.delete(&id_of_payment(&paid)).await.0, Status::Conflict);
}

#[sqlx::test]
async fn payments_el_filtro_de_deudores_refleja_los_saldos_reales(pool: PgPool) {
    let fx = Fixture::new(&pool).await;
    let debtors = || async {
        let (_, page) = send(&fx.client, Method::Get, "/api/v1/customers?debtors=1", &fx.token).await;
        page["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|c| c["id"].clone())
            .collect::<Vec<_>>()
    };
    let invoice = fx.credit(json!(10)).await;
    assert_eq!(debtors().await, [json!(fx.customer)]);
    let paid = fx.paid(&invoice, json!({ "amount": 10, "currency": "USD" })).await;
    assert!(debtors().await.is_empty());
    fx.delete(&id_of_payment(&paid)).await;
    assert_eq!(debtors().await, [json!(fx.customer)]);
}
