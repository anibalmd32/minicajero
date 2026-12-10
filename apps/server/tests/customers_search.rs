#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::json;
use sqlx::PgPool;
use support::customers::{created, fake_function, field_of, juan, person, search, setup, with};

#[sqlx::test]
async fn customers_busca_por_nombre_documento_y_telefono(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    created(&client, &token, with(juan(), json!({ "phone": "0412-1234567" }))).await;
    let maria = json!({ "first_name": "María", "last_name": "González", "doc_type": "E", "doc_number": "8123456" });
    created(&client, &token, maria).await;
    let delta =
        json!({ "first_name": "Inversiones", "last_name": "Delta", "doc_type": "J", "doc_number": "J-40123456-7" });
    created(&client, &token, delta).await;
    let expected: [(&str, &[&str]); 13] = [
        ("juan", &["Pérez"]),
        ("carlos pér", &["Pérez"]),
        ("V-1234", &["Pérez"]),
        ("v12345678", &["Pérez"]),
        ("E-1234", &[]),
        ("8123", &["González"]),
        ("J-401234567", &["Delta"]),
        ("J-40123456-7", &["Delta"]),
        ("V 1234", &["Pérez"]),
        ("j 4012", &["Delta"]),
        ("0412-123", &["Pérez"]),
        ("V-0012345678", &["Pérez"]),
        ("%", &[]),
    ];
    for (q, names) in expected {
        assert_eq!(field_of(&client, &token, q, "last_name").await, names, "{q}");
    }
    assert_eq!(search(&client, &token, "").await.1["total"], 3);
}

#[sqlx::test]
async fn customers_busca_y_ordena_sin_mayusculas_ni_tildes(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    person(&client, &token, "José Ángel", "Núñez", "20111222").await;
    person(&client, &token, "Óscar", "Ávila", "20111223").await;
    person(&client, &token, "Zoe", "Bello", "20111224").await;
    person(&client, &token, "Ana", "Zapata", "20111225").await;
    for q in ["jose", "JOSÉ", "ángel", "ANGEL", "NÚÑEZ", "nunez"] {
        assert_eq!(field_of(&client, &token, q, "first_name").await, ["José Ángel"], "{q}");
    }
    for q in ["oscar", "óscar", "AVILA"] {
        assert_eq!(field_of(&client, &token, q, "first_name").await, ["Óscar"], "{q}");
    }
    assert_eq!(
        field_of(&client, &token, "", "first_name").await,
        ["Ana", "José Ángel", "Óscar", "Zoe"]
    );
}

#[sqlx::test]
async fn customers_la_busqueda_combina_nombre_y_apellidos_y_se_actualiza(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let jose = person(&client, &token, "José", "Peña Ñáñez", "20111230").await;
    person(&client, &token, "Josefina", "Ruiz", "20111231").await;
    assert_eq!(
        field_of(&client, &token, "jose", "first_name").await,
        ["José", "Josefina"]
    );
    for q in ["jose pena", "JOSÉ NANEZ", "pena nanez"] {
        assert_eq!(field_of(&client, &token, q, "first_name").await, ["José"], "{q}");
    }
    let path = format!("/api/v1/customers/{}", jose["id"].as_str().expect("id"));
    let body = json!({ "first_name": "Ángel", "last_name": "Ávila", "doc_type": "V", "doc_number": "20111230" });
    support::auth::send_json(&client, rocket::http::Method::Put, &path, &token, &body).await;
    assert_eq!(field_of(&client, &token, "angel avila", "first_name").await, ["Ángel"]);
    assert!(field_of(&client, &token, "pena", "first_name").await.is_empty());
}

#[sqlx::test]
async fn customers_la_busqueda_trata_comodines_como_texto(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    person(&client, &token, "Ana_Maria", "Pérez", "20111226").await;
    person(&client, &token, "Ana Maria", "Mora", "20111227").await;
    assert_eq!(field_of(&client, &token, "ana_m", "first_name").await, ["Ana_Maria"]);
    assert!(field_of(&client, &token, "%", "first_name").await.is_empty());
}

async fn three_customers(client: &rocket::local::asynchronous::Client, token: &str) -> serde_json::Value {
    let debtor = created(client, token, juan()).await;
    for (name, doc) in [("Ana", "22333444"), ("Luis", "11222333")] {
        created(
            client,
            token,
            with(juan(), json!({ "first_name": name, "doc_number": doc })),
        )
        .await;
    }
    debtor
}

#[sqlx::test]
async fn customers_pagina_el_listado(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    three_customers(&client, &token).await;
    let (_, second) = search(&client, &token, "debtors=0&limit=2&offset=2").await;
    assert_eq!(second["total"], 3);
    assert_eq!(second["items"][0]["first_name"], "Luis");
}

#[sqlx::test]
async fn customers_filtra_deudores(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let debtor = three_customers(&client, &token).await;
    assert_eq!(search(&client, &token, "debtors=1").await.1["total"], 0);
    let debtor_id = debtor["id"].as_str().expect("id");
    let body = format!("SELECT CASE WHEN p_customer_id = '{debtor_id}' THEN 3000::BIGINT ELSE 0 END");
    fake_function(&pool, "customer_balance_usd_cents", &body).await;
    let (_, debtors) = search(&client, &token, "debtors=1").await;
    assert_eq!(debtors["total"], 1);
    assert_eq!(
        (
            debtors["items"][0]["id"].clone(),
            debtors["items"][0]["balance_usd_cents"].clone()
        ),
        (debtor["id"].clone(), json!(3000))
    );
    assert_eq!(search(&client, &token, "q=ana&debtors=1").await.1["total"], 0);
}

#[sqlx::test]
async fn customers_rechaza_parametros_de_busqueda_invalidos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    assert_eq!(search(&client, &token, "debtors=si").await.0, Status::BadRequest);
    let (status, body) = search(&client, &token, &format!("q={}", "x".repeat(101))).await;
    assert_eq!(
        (status, body["details"]["q"].clone()),
        (Status::BadRequest, json!("Debe tener como máximo 100 caracteres"))
    );
    assert_eq!(search(&client, &token, "limit=500").await.0, Status::BadRequest);
}
