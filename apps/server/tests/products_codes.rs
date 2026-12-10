#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{send, send_json};
use support::products::{by_code, create, created, details, harina, list, path_of, setup};

#[sqlx::test]
async fn products_admite_los_formatos_de_codigo_de_barras(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let codes = [
        "7591234567890",
        "75912345",
        "012345678905",
        "12345678901231",
        "ABC-12 $/+%",
        "Lote#42;x=1",
    ];
    for code in codes {
        let product = created(&client, &token, json!({ "name": code, "code": code, "price_usd": 1 })).await;
        assert_eq!(product["code"], code.to_uppercase());
    }
    let long = "9".repeat(64);
    assert_eq!(
        created(
            &client,
            &token,
            json!({ "name": "Largo", "code": long, "price_usd": 1 })
        )
        .await["code"],
        long
    );
    for code in ["9".repeat(65), "ñandú".to_owned(), "tab\tcode".to_owned()] {
        assert!(
            details(&client, &token, json!({ "name": "X", "code": code, "price_usd": 1 })).await["code"].is_string()
        );
    }
}

#[sqlx::test]
async fn products_busca_por_codigo_exacto_tambien_inactivos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let body = json!({ "name": "Harina PAN", "code": "Lote-a1", "price_usd": 1, "active": false });
    let product = created(&client, &token, body).await;
    for code in ["lote-A1", "  LOTE-A1 ", "\u{FEFF}lote-a1"] {
        let (status, found) = by_code(&client, &token, code).await;
        assert_eq!(
            (status, found["id"].clone(), found["active"].clone()),
            (Status::Ok, product["id"].clone(), json!(false))
        );
    }
    let (status, missing) = by_code(&client, &token, "7591234567890").await;
    assert_eq!(
        (status, missing["error"].clone()),
        (
            Status::NotFound,
            json!("No hay ningún producto con el código 7591234567890")
        )
    );
    for code in ["LOTE", ""] {
        assert_eq!(by_code(&client, &token, code).await.0, Status::NotFound);
    }
}

#[sqlx::test]
async fn products_abc_1_y_abc_1_chocan_en_un_negocio_y_conviven_en_dos(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    created(
        &client,
        &token_a,
        json!({ "name": "Uno", "code": "abc-1", "price_usd": 1 }),
    )
    .await;
    let (status, _) = create(
        &client,
        &token_a,
        json!({ "name": "Dos", "code": "ABC-1", "price_usd": 1 }),
    )
    .await;
    assert_eq!(status, Status::Conflict);
    created(
        &client,
        &token_b,
        json!({ "name": "Dos", "code": "ABC-1", "price_usd": 1 }),
    )
    .await;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM products WHERE code = 'ABC-1'")
        .fetch_one(&pool)
        .await
        .expect("conteo");
    assert_eq!(count, 2);
}

#[sqlx::test]
async fn products_el_negocio_b_no_ve_cambia_ni_borra_productos_de_a(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    let product = created(&client, &token_a, harina()).await;
    let path = path_of(&product);
    assert_eq!(send(&client, Method::Get, &path, &token_b).await.0, Status::NotFound);
    assert_eq!(
        send_json(&client, Method::Put, &path, &token_b, &harina()).await.0,
        Status::NotFound
    );
    assert_eq!(send(&client, Method::Delete, &path, &token_b).await.0, Status::NotFound);
    assert_eq!(by_code(&client, &token_b, "HAR-001").await.0, Status::NotFound);
    assert_eq!(list(&client, &token_b, "").await.1["total"], 0);
    assert_eq!(
        send(&client, Method::Get, &path, &token_a).await.1["name"],
        "Harina PAN 1kg"
    );
}

#[sqlx::test]
async fn products_eventos_de_alta_cambio_y_baja(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(
        &client,
        &token,
        json!({ "code": "har-001", "name": "Harina", "price_usd": 1.25 }),
    )
    .await;
    support::products::update(
        &client,
        &token,
        &product,
        json!({ "code": "har-001", "name": "Harina", "price_usd": 1.25 }),
    )
    .await;
    support::products::update(&client, &token, &product, json!({ "name": "Otra", "price_usd": 2 })).await;
    send(&client, Method::Delete, &path_of(&product), &token).await;
    let payloads: Vec<Value> =
        sqlx::query_scalar("SELECT payload FROM business_events WHERE type = 'product.changed' ORDER BY seq")
            .fetch_all(&pool)
            .await
            .expect("eventos");
    let actions: Vec<Value> = payloads.iter().map(|payload| payload["action"].clone()).collect();
    assert_eq!(actions, [json!("created"), json!("updated"), json!("deleted")]);
}
