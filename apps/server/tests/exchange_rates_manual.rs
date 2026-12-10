#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::rate_api::{current, manual, mode, refresh, setup};
use support::rates::API_DATE;

#[sqlx::test]
async fn exchange_rates_fijar_la_manual_pasa_a_modo_manual(pool: PgPool) {
    let (client, token, rates) = setup(&pool).await;
    rates.answer("40", API_DATE);
    refresh(&client, &token).await;
    let (status, overview) = manual(&client, &token, json!(41.1234)).await;
    assert_eq!(status, Status::Ok);
    assert_eq!(overview["rate"], json!(41.1234));
    assert_eq!(
        (overview["source"].clone(), overview["mode"].clone()),
        (json!("manual"), json!("manual"))
    );
    assert_eq!(overview["api_date"], Value::Null);
    assert_eq!(current(&client, &token).await["rate"], json!(41.1234));
}

#[sqlx::test]
async fn exchange_rates_volver_a_auto_usa_la_oficial(pool: PgPool) {
    let (client, token, rates) = setup(&pool).await;
    rates.answer("40", API_DATE);
    refresh(&client, &token).await;
    manual(&client, &token, json!(45)).await;
    let (status, overview) = mode(&client, &token, "auto").await;
    assert_eq!(status, Status::Ok);
    assert_eq!(
        (overview["rate"].clone(), overview["source"].clone()),
        (json!(40), json!("api"))
    );
}

#[sqlx::test]
async fn exchange_rates_auto_sin_oficial_sincroniza_y_si_falla_usa_la_manual(pool: PgPool) {
    let (client, token, rates) = setup(&pool).await;
    manual(&client, &token, json!(45)).await;
    let (_, failed) = mode(&client, &token, "auto").await;
    assert_eq!(
        (failed["rate"].clone(), failed["source"].clone()),
        (json!(45), json!("manual"))
    );
    assert_eq!(
        (failed["mode"].clone(), failed["status"]["online"].clone()),
        (json!("auto"), json!(false))
    );
    manual(&client, &token, json!(45)).await;
    rates.answer("46", API_DATE);
    let (_, synced) = mode(&client, &token, "auto").await;
    assert_eq!(
        (synced["rate"].clone(), synced["source"].clone()),
        (json!(46), json!("api"))
    );
}

#[sqlx::test]
async fn exchange_rates_valida_la_tasa_manual_y_el_modo(pool: PgPool) {
    let (client, token, _) = setup(&pool).await;
    for rate in [
        json!(0),
        json!(-1),
        json!("40"),
        Value::Null,
        json!(40.12345),
        json!(2e9),
    ] {
        let (status, body) = manual(&client, &token, rate).await;
        assert_eq!(
            (status, body["error"].clone()),
            (Status::BadRequest, json!("Revisa la tasa de cambio"))
        );
    }
    let (status, body) = mode(&client, &token, "otro").await;
    assert_eq!(
        (status, body["error"].clone()),
        (Status::BadRequest, json!("Modo de tasa inválido"))
    );
    let (status, body) = mode(&client, &token, "manual").await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        body["error"],
        "No hay una tasa manual registrada. Fija una tasa manual primero."
    );
}
