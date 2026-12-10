#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::auth::{activated_business, send};
use support::invoices::{cash_sale, credit_sale, customer, get, id_of, product, search, sell, set_rate, setup, sold};

#[sqlx::test]
async fn invoices_el_negocio_b_no_ve_ni_usa_datos_de_a(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    set_rate(&client, &token_a, json!(40)).await;
    let ana = customer(&client, &token_a, "12345678", "Ana", "Pérez").await;
    let pan = product(&client, &token_a, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let invoice = sold(&client, &token_a, &credit_sale(&ana, &pan, 1)).await;
    let (token_b, _) = activated_business(&client, &pool, "b@b.co").await;
    set_rate(&client, &token_b, json!(40)).await;
    assert_eq!(get(&client, &token_b, &id_of(&invoice)).await.0, Status::NotFound);
    let (status, page) = search(&client, &token_b, "").await;
    assert_eq!((status, page["total"].clone()), (Status::Ok, json!(0)));
    assert_eq!(sell(&client, &token_b, &cash_sale(&pan, 1)).await.0, Status::BadRequest);
    let own = product(
        &client,
        &token_b,
        json!({ "name": "Pan B", "price_usd": 1, "stock": 5 }),
    )
    .await;
    let (status, error) = sell(&client, &token_b, &credit_sale(&ana, &own, 1)).await;
    assert_eq!(
        (status, error["details"]["customer_id"].clone()),
        (Status::BadRequest, json!("El cliente no existe"))
    );
    assert_eq!(sold(&client, &token_b, &cash_sale(&own, 1)).await["number"], 1);
    let (_, list_a) = search(&client, &token_a, "").await;
    assert_eq!(list_a["total"], 1);
}

#[sqlx::test]
async fn invoices_no_se_borran_clientes_ni_productos_con_facturas(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let ana = customer(&client, &token, "12345678", "Ana", "Pérez").await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    sold(&client, &token, &credit_sale(&ana, &pan, 1)).await;
    let (status, error) = send(&client, Method::Delete, &format!("/api/v1/customers/{ana}"), &token).await;
    let message = json!("No se puede eliminar el cliente porque tiene 1 factura registrada");
    assert_eq!((status, error["error"].clone()), (Status::Conflict, message));
    let (status, error) = send(&client, Method::Delete, &format!("/api/v1/products/{pan}"), &token).await;
    assert_eq!(status, Status::Conflict);
    assert!(error["error"].as_str().expect("mensaje").contains("1 venta registrada"));
}
