#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::products::{create, created, details, harina, setup, update};

#[sqlx::test]
async fn products_crea_con_centavos_codigo_en_mayusculas_y_valores_por_defecto(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = created(&client, &token, harina()).await;
    let expected = json!({ "code": "HAR-001", "name": "Harina PAN 1kg", "price_usd_cents": 125, "stock": 10,
                           "active": true, "low_stock": false });
    for (field, value) in expected.as_object().expect("objeto") {
        assert_eq!(&product[field], value, "{field}");
    }
    let minimal = created(&client, &token, json!({ "name": "Agua", "price_usd": 0.5 })).await;
    assert_eq!(
        (minimal["code"].clone(), minimal["stock"].clone()),
        (Value::Null, json!(0))
    );
    assert_eq!(
        (minimal["active"].clone(), minimal["low_stock"].clone()),
        (json!(true), json!(true))
    );
}

#[sqlx::test]
async fn products_informa_errores_por_campo(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let required = "Este campo es obligatorio";
    assert_eq!(
        details(&client, &token, json!({})).await,
        json!({ "name": required, "price_usd": required })
    );
    let invalid = json!({ "code": "café", "name": "!!!", "price_usd": 1.234, "stock": -1, "active": "si" });
    let errors = details(&client, &token, invalid).await;
    let mut keys: Vec<_> = errors.as_object().expect("objeto").keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["active", "code", "name", "price_usd", "stock"]);
    let stock = details(&client, &token, json!({ "name": "X", "price_usd": 1, "stock": 1.5 })).await;
    assert_eq!(stock["stock"], "Debe ser un número entero");
    assert!(details(&client, &token, json!({ "name": "X", "price_usd": -1 })).await["price_usd"].is_string());
    let text = details(&client, &token, json!({ "name": "X", "price_usd": "12.5" })).await;
    assert_eq!(text["price_usd"], "Debe ser un número");
}

#[sqlx::test]
async fn products_409_con_detalle_si_el_codigo_existe(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let first = created(&client, &token, harina()).await;
    let mut other_body = harina();
    other_body["code"] = "OTRO".into();
    let other = created(&client, &token, other_body).await;
    let mut same = harina();
    same["code"] = "HAR-001".into();
    let (status, body) = create(&client, &token, same).await;
    assert_eq!(status, Status::Conflict);
    assert!(body["details"]["code"].as_str().expect("detalle").contains("HAR-001"));
    let (status, body) = update(&client, &token, &other, harina()).await;
    assert_eq!(
        (status, body["error"].clone()),
        (Status::Conflict, json!("Ya existe un producto con el código HAR-001"))
    );
    let mut renamed = harina();
    renamed["name"] = "Harina".into();
    assert_eq!(update(&client, &token, &first, renamed).await.1["name"], "Harina");
    for code in [json!(""), Value::Null] {
        let mut body = harina();
        body["code"] = code;
        assert_eq!(created(&client, &token, body).await["code"], Value::Null);
    }
}
