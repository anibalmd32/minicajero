#![allow(clippy::expect_used, dead_code)]

mod support;

use serde_json::json;
use sqlx::PgPool;
use support::products::{created, list, names, setup, update};

fn query(q: &str) -> String {
    format!("q={}", support::customers::urlencode(q))
}

#[sqlx::test]
async fn products_busca_por_nombre_o_codigo_y_codigo_exacto_primero(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    for (name, code) in [
        ("Café molido", Some("CAF-1")),
        ("Azúcar", Some("AZ-1")),
        ("Arroz", Some("7591234")),
    ] {
        created(&client, &token, json!({ "name": name, "code": code, "price_usd": 1 })).await;
    }
    created(
        &client,
        &token,
        json!({ "name": "Galletas 7591234 pack", "price_usd": 1 }),
    )
    .await;
    let cases: [(&str, &[&str]); 6] = [
        ("cafe", &["Café molido"]),
        ("AZUCAR", &["Azúcar"]),
        ("caf-1", &["Café molido"]),
        ("7591234", &["Arroz", "Galletas 7591234 pack"]),
        ("galletas pack", &["Galletas 7591234 pack"]),
        ("%", &[]),
    ];
    for (q, expected) in cases {
        assert_eq!(names(&client, &token, &query(q)).await, expected, "{q}");
    }
    assert_eq!(list(&client, &token, "").await.1["total"], 4);
}

#[sqlx::test]
async fn products_busca_sin_tildes_ni_mayusculas_tambien_tras_editar(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let pina = created(
        &client,
        &token,
        json!({ "name": "Jugo de Piña", "code": "jp-01", "price_usd": 2 }),
    )
    .await;
    created(&client, &token, json!({ "name": "PIÑATA grande", "price_usd": 5 })).await;
    created(&client, &token, json!({ "name": "Pino", "price_usd": 1 })).await;
    for q in ["pina", "PIÑA"] {
        assert_eq!(
            names(&client, &token, &query(q)).await,
            ["Jugo de Piña", "PIÑATA grande"]
        );
    }
    for q in ["jugo pina", "pina jp-01", "JP-01"] {
        assert_eq!(names(&client, &token, &query(q)).await, ["Jugo de Piña"]);
    }
    let body = json!({ "name": "Néctar de Guanábana", "code": "NG-1", "price_usd": 2 });
    update(&client, &token, &pina, body).await;
    assert_eq!(
        names(&client, &token, &query("nectar guanabana")).await,
        ["Néctar de Guanábana"]
    );
    assert_eq!(names(&client, &token, &query("ng-1")).await, ["Néctar de Guanábana"]);
    assert!(names(&client, &token, &query("jp-01")).await.is_empty());
    assert_eq!(names(&client, &token, &query("pina")).await, ["PIÑATA grande"]);
}

#[sqlx::test]
async fn products_codigo_exacto_primero_aunque_se_escriba_en_minusculas(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    created(
        &client,
        &token,
        json!({ "name": "Aceite", "code": "ABC-0011", "price_usd": 1 }),
    )
    .await;
    created(
        &client,
        &token,
        json!({ "name": "Zanahoria", "code": "ABC-001", "price_usd": 1 }),
    )
    .await;
    for q in ["ABC-001", "abc-001"] {
        assert_eq!(names(&client, &token, &query(q)).await, ["Zanahoria", "Aceite"]);
    }
}

#[sqlx::test]
async fn products_comodines_y_barra_invertida_son_texto(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    for name in ["Descuento 50% leche", "Jugo_naranja", "Jugo de naranja"] {
        created(&client, &token, json!({ "name": name, "price_usd": 1 })).await;
    }
    created(
        &client,
        &token,
        json!({ "name": "Caja AB", "code": "AB-1", "price_usd": 1 }),
    )
    .await;
    assert_eq!(names(&client, &token, &query("50%")).await, ["Descuento 50% leche"]);
    assert_eq!(names(&client, &token, &query("jugo_n")).await, ["Jugo_naranja"]);
    assert!(names(&client, &token, &query("a\\b")).await.is_empty());
}
