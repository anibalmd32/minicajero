#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::send;
use support::rate_api::{current, manual, mode, refresh, setup};
use support::rates::API_DATE;

#[sqlx::test]
async fn exchange_rates_historial_del_mas_reciente_al_mas_antiguo(pool: PgPool) {
    let (client, token, rates) = setup(&pool).await;
    rates.answer("40", API_DATE);
    refresh(&client, &token).await;
    manual(&client, &token, json!(41)).await;
    manual(&client, &token, json!(42)).await;
    let path = "/api/v1/exchange-rate/history?limit=2&offset=0";
    let page = send(&client, Method::Get, path, &token).await.1;
    assert_eq!(page["total"], 3);
    let rates_of = |page: &Value| {
        page["items"]
            .as_array()
            .expect("lista")
            .iter()
            .map(|i| i["rate"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(rates_of(&page), [json!(42), json!(41)]);
    let page = send(
        &client,
        Method::Get,
        "/api/v1/exchange-rate/history?limit=2&offset=2",
        &token,
    )
    .await
    .1;
    assert_eq!(rates_of(&page), [json!(40)]);
    let (status, _) = send(&client, Method::Get, "/api/v1/exchange-rate/history?limit=0", &token).await;
    assert_eq!(status, Status::BadRequest);
}

#[sqlx::test]
async fn exchange_rates_dos_negocios_con_modos_distintos_tienen_tasas_distintas(pool: PgPool) {
    let (client, token_a, rates) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    rates.answer("40", API_DATE);
    refresh(&client, &token_a).await;
    manual(&client, &token_b, json!(50)).await;
    assert_eq!(current(&client, &token_a).await["rate"], 40);
    assert_eq!(current(&client, &token_b).await["rate"], 50);
    let history_a = send(&client, Method::Get, "/api/v1/exchange-rate/history", &token_a)
        .await
        .1;
    assert_eq!(history_a["total"], 1);
    let (status, _) = mode(&client, &token_a, "manual").await;
    assert_eq!(status, Status::Conflict);
}

#[sqlx::test]
async fn exchange_rates_refresh_una_vez_por_minuto_por_negocio(pool: PgPool) {
    let (client, token_a, rates) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    rates.answer("40", API_DATE);
    assert_eq!(refresh(&client, &token_a).await.0, Status::Ok);
    let (status, body) = refresh(&client, &token_a).await;
    assert_eq!(
        (status, body["error"].clone()),
        (
            Status::TooManyRequests,
            json!("Demasiados intentos. Inténtalo de nuevo en unos minutos")
        )
    );
    assert_eq!(refresh(&client, &token_b).await.0, Status::Ok);
}

#[sqlx::test]
async fn exchange_rates_cambiar_manual_o_modo_emite_rate_changed(pool: PgPool) {
    let (client, token, _) = setup(&pool).await;
    manual(&client, &token, json!(45)).await;
    mode(&client, &token, "manual").await;
    mode(&client, &token, "auto").await;
    let payloads: Vec<Value> =
        sqlx::query_scalar("SELECT payload FROM business_events WHERE type = 'rate.changed' ORDER BY seq")
            .fetch_all(&pool)
            .await
            .expect("eventos");
    let modes: Vec<Value> = payloads.iter().map(|payload| payload["mode"].clone()).collect();
    assert_eq!(modes, [json!("manual"), json!("auto")]);
    assert_eq!(payloads[0]["rate"], 45);
}
