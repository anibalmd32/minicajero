#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::send;
use support::products::{created, harina, path_of, setup};
use support::stock::{history, patch};

fn movement_rows(page: &Value) -> Vec<Value> {
    let items = page["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|m| json!([m["delta"], m["stock_after"], m["reason"], m["note"]]))
        .collect()
}

#[sqlx::test]
async fn stock_delta_y_set_con_historial(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let body = json!({ "delta": 5, "reason": " Compra   proveedor " });
    assert_eq!(patch(&client, &token, &product, body).await.1["stock"], 15);
    assert_eq!(
        patch(&client, &token, &product, json!({ "delta": -3 })).await.1["stock"],
        12
    );
    let (_, counted) = patch(&client, &token, &product, json!({ "set": 4, "reason": "Conteo" })).await;
    assert_eq!(
        (counted["stock"].clone(), counted["low_stock"].clone()),
        (json!(4), json!(true))
    );
    assert_eq!(
        patch(&client, &token, &product, json!({ "set": 4 })).await.1["stock"],
        4
    );
    let (_, page) = history(&client, &token, &product).await;
    assert_eq!(page["total"], 4);
    let rows = movement_rows(&page);
    let expected = [
        json!([-8, 4, "adjustment", "Conteo"]),
        json!([-3, 12, "adjustment", null]),
        json!([5, 15, "adjustment", "Compra proveedor"]),
        json!([10, 10, "initial", null]),
    ];
    assert_eq!(rows, expected);
    assert_eq!(page["items"][0]["device_name"], "Caja 1");
}

#[sqlx::test]
async fn stock_no_deja_el_stock_negativo(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let (status, body) = patch(&client, &token, &product, json!({ "delta": -11 })).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        body["error"],
        "Stock insuficiente: hay 10 unidades y se intentan retirar 11 unidades"
    );
    assert_eq!(body["details"]["delta"], "Como máximo puedes retirar 10 unidades");
    assert_eq!(
        send(&client, Method::Get, &path_of(&product), &token).await.1["stock"],
        10
    );
    assert_eq!(
        patch(&client, &token, &product, json!({ "delta": -10 })).await.1["stock"],
        0
    );
}

#[sqlx::test]
async fn stock_valida_el_cuerpo_del_ajuste(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let invalid = [
        json!({}),
        json!({ "delta": 1, "set": 2 }),
        json!({ "delta": 0 }),
        json!({ "delta": 1.5 }),
        json!({ "set": -1 }),
        json!({ "set": "3" }),
        json!({ "delta": 1, "reason": "x".repeat(201) }),
    ];
    for body in invalid {
        let (status, response) = patch(&client, &token, &product, body.clone()).await;
        assert_eq!(
            (status, response["error"].clone()),
            (Status::BadRequest, json!("Revisa el ajuste de stock")),
            "{body}"
        );
    }
}

#[sqlx::test]
async fn stock_maximo_y_producto_inexistente(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let (_, response) = patch(&client, &token, &product, json!({ "delta": 1_000_000_000 })).await;
    assert!(
        response["details"]["delta"]
            .as_str()
            .expect("texto")
            .contains("superar")
    );
    let missing = json!({ "id": uuid::Uuid::now_v7().to_string() });
    assert_eq!(
        patch(&client, &token, &missing, json!({ "delta": 1 })).await.0,
        Status::NotFound
    );
    assert_eq!(history(&client, &token, &missing).await.0, Status::NotFound);
}

#[sqlx::test]
async fn stock_un_producto_con_movimientos_no_se_borra(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let (status, body) = send(&client, Method::Delete, &path_of(&product), &token).await;
    assert_eq!(status, Status::Conflict);
    assert!(body["error"].as_str().expect("texto").contains("Desactívalo"));
    let empty = created(&client, &token, json!({ "name": "Sin stock", "price_usd": 1 })).await;
    assert_eq!(
        send(&client, Method::Delete, &path_of(&empty), &token).await.0,
        Status::NoContent
    );
}
