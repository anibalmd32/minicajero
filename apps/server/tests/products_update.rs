#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::send;
use support::products::{created, harina, path_of, setup, update};

#[sqlx::test]
async fn products_actualiza_y_conserva_codigo_y_estado_si_se_omiten(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    assert_eq!(send(&client, Method::Get, &path_of(&product), &token).await.1, product);
    let body = json!({ "name": "Harina", "price_usd": 2, "active": false });
    let (_, inactive) = update(&client, &token, &product, body).await;
    assert_eq!(
        (inactive["code"].clone(), inactive["price_usd_cents"].clone()),
        (json!("HAR-001"), json!(200))
    );
    assert_eq!(
        (inactive["active"].clone(), inactive["stock"].clone()),
        (json!(false), json!(10))
    );
    let kept = update(&client, &token, &product, json!({ "name": "Harina", "price_usd": 2 }))
        .await
        .1;
    assert_eq!(
        (kept["code"].clone(), kept["active"].clone()),
        (json!("HAR-001"), json!(false))
    );
}

#[sqlx::test]
async fn products_el_codigo_se_borra_o_cambia_al_editar(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let code_of = |code: Value| json!({ "name": "Harina", "price_usd": 2, "code": code });
    assert_eq!(
        update(&client, &token, &product, code_of(json!(""))).await.1["code"],
        Value::Null
    );
    assert_eq!(
        update(&client, &token, &product, code_of(json!("har-002"))).await.1["code"],
        "HAR-002"
    );
    assert_eq!(
        update(&client, &token, &product, code_of(Value::Null)).await.1["code"],
        Value::Null
    );
}

#[sqlx::test]
async fn products_put_no_cambia_el_stock(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    assert_eq!(update(&client, &token, &product, harina()).await.1["stock"], 10);
    let mut changed = harina();
    changed["stock"] = 11.into();
    let (status, body) = update(&client, &token, &product, changed).await;
    assert_eq!(status, Status::BadRequest);
    assert!(
        body["details"]["stock"]
            .as_str()
            .expect("detalle")
            .contains("ajuste de stock")
    );
}

#[sqlx::test]
async fn products_elimina_si_no_tiene_ventas_y_si_no_409(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let free = created(&client, &token, json!({ "name": "Libre", "price_usd": 1 })).await;
    assert_eq!(
        send(&client, Method::Delete, &path_of(&free), &token).await.0,
        Status::NoContent
    );
    let (status, body) = send(&client, Method::Get, &path_of(&free), &token).await;
    assert_eq!(
        (status, body["error"].clone()),
        (Status::NotFound, json!("Producto no encontrado"))
    );
    assert_eq!(
        send(&client, Method::Delete, &path_of(&free), &token).await.0,
        Status::NotFound
    );
    let sold = created(&client, &token, json!({ "name": "Vendido", "price_usd": 1 })).await;
    let sql = "CREATE OR REPLACE FUNCTION product_sales_count(p_business_id UUID, p_product_id UUID) RETURNS BIGINT
               LANGUAGE sql STABLE AS $$ SELECT 1::BIGINT $$";
    sqlx::query(sql).execute(&pool).await.expect("función");
    let (status, body) = send(&client, Method::Delete, &path_of(&sold), &token).await;
    assert_eq!(status, Status::Conflict);
    assert!(body["error"].as_str().expect("texto").contains("Desactívalo"));
    assert_eq!(send(&client, Method::Get, &path_of(&sold), &token).await.0, Status::Ok);
}
