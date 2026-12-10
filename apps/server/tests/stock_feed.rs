#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::products::setup;
use support::stock::{feed, history, patch, product_with_stock};

fn reasons(page: &Value) -> Vec<Value> {
    page["items"]
        .as_array()
        .expect("lista")
        .iter()
        .map(|m| m["reason"].clone())
        .collect()
}

#[sqlx::test]
async fn stock_movimientos_del_negocio_con_filtros_y_cursor(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let pan = product_with_stock(&client, &token, "Pan", 10).await;
    let leche = product_with_stock(&client, &token, "Leche", 5).await;
    patch(&client, &token, &pan, json!({ "delta": -2 })).await;
    patch(&client, &token, &leche, json!({ "delta": 3 })).await;
    let (_, all) = feed(&client, &token, "").await;
    assert_eq!(
        reasons(&all),
        [
            json!("adjustment"),
            json!("adjustment"),
            json!("initial"),
            json!("initial")
        ]
    );
    assert_eq!(all["items"][0]["product_name"], "Leche");
    assert_eq!(all["next_cursor"], Value::Null);
    let pan_id = pan["id"].as_str().expect("id");
    let (_, only_pan) = feed(&client, &token, &format!("product_id={pan_id}")).await;
    assert_eq!(only_pan["items"].as_array().expect("lista").len(), 2);
    let (_, initial) = feed(&client, &token, "reason=initial").await;
    assert_eq!(reasons(&initial), [json!("initial"), json!("initial")]);
    let (_, first_page) = feed(&client, &token, "limit=3").await;
    let cursor = first_page["next_cursor"].as_str().expect("cursor");
    let (_, rest) = feed(&client, &token, &format!("limit=3&cursor={cursor}")).await;
    assert_eq!(rest["items"].as_array().expect("lista").len(), 1);
    assert_eq!(rest["items"][0]["product_name"], "Pan");
}

#[sqlx::test]
async fn stock_filtros_por_dispositivo_y_fechas(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    product_with_stock(&client, &token, "Pan", 10).await;
    let (_, all) = feed(&client, &token, "").await;
    let device = all["items"][0]["device_id"].as_str().expect("dispositivo").to_owned();
    assert_eq!(
        feed(&client, &token, &format!("device_id={device}")).await.1["items"]
            .as_array()
            .expect("lista")
            .len(),
        1
    );
    let other = uuid::Uuid::now_v7();
    assert!(
        feed(&client, &token, &format!("device_id={other}")).await.1["items"]
            .as_array()
            .expect("lista")
            .is_empty()
    );
    let (_, past) = feed(&client, &token, "from=2020-01-01&to=2020-01-31").await;
    assert!(past["items"].as_array().expect("lista").is_empty());
    let (_, wide) = feed(&client, &token, "from=2020-01-01&to=2999-12-31").await;
    assert_eq!(wide["items"].as_array().expect("lista").len(), 1);
}

#[sqlx::test]
async fn stock_rechaza_filtros_invalidos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    for (query, field) in [
        ("reason=robo", "reason"),
        ("from=ayer", "from"),
        ("product_id=x", "product_id"),
        ("cursor=x", "cursor"),
    ] {
        let (status, body) = feed(&client, &token, query).await;
        assert_eq!(status, Status::BadRequest, "{query}");
        assert!(body["details"][field].is_string(), "{query}");
    }
    assert_eq!(feed(&client, &token, "limit=0").await.0, Status::BadRequest);
}

#[sqlx::test]
async fn stock_el_negocio_b_no_ve_ni_ajusta_el_stock_de_a(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    let product = product_with_stock(&client, &token_a, "Pan", 10).await;
    assert_eq!(
        patch(&client, &token_b, &product, json!({ "delta": -1 })).await.0,
        Status::NotFound
    );
    assert_eq!(history(&client, &token_b, &product).await.0, Status::NotFound);
    let product_id = product["id"].as_str().expect("id");
    let (_, foreign) = feed(&client, &token_b, &format!("product_id={product_id}")).await;
    assert!(foreign["items"].as_array().expect("lista").is_empty());
    assert!(
        feed(&client, &token_b, "").await.1["items"]
            .as_array()
            .expect("lista")
            .is_empty()
    );
    assert_eq!(support::stock::stock_of(&pool, &product).await, 10);
}
