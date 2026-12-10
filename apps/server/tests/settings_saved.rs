#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::settings::{PATH, details, get, put, settings_events, setup, valid_settings};

#[sqlx::test]
async fn settings_guarda_y_normaliza_la_configuracion_completa(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let (status, saved) = put(&client, &token, valid_settings()).await;
    assert_eq!(status, Status::Ok);
    let mut expected = valid_settings();
    expected["business_name"] = "Bodega La Esquina".into();
    expected["business_rif"] = "J-12345678-9".into();
    assert_eq!(saved, expected);
    assert_eq!(get(&client, &token).await, expected);
}

#[sqlx::test]
async fn settings_los_omitidos_se_conservan_y_los_vacios_se_limpian(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    put(&client, &token, valid_settings()).await;
    let body = json!({ "display_currency": "USD", "business_phone": "", "iva_percent": 12.75 });
    let (_, saved) = put(&client, &token, body).await;
    assert_eq!(saved["business_name"], "Bodega La Esquina");
    assert_eq!(saved["business_phone"], "");
    assert_eq!(saved["iva_percent"], 12.75);
    assert_eq!(saved["display_currency"], "USD");
}

#[sqlx::test]
async fn settings_rechaza_datos_invalidos_sin_guardar_nada(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let invalid = json!({
        "business_name": " ", "business_rif": "X123", "business_phone": "abc", "iva_percent": 100.5,
        "display_currency": "EUR"
    });
    let errors = details(&client, &token, invalid).await;
    let mut keys: Vec<_> = errors.as_object().expect("objeto").keys().cloned().collect();
    keys.sort();
    let expected = [
        "business_name",
        "business_phone",
        "business_rif",
        "display_currency",
        "iva_percent",
    ];
    assert_eq!(keys, expected);
    assert_eq!(get(&client, &token).await["display_currency"], "USD");
}

#[sqlx::test]
async fn settings_iva_con_2_decimales_y_numerico(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let iva_error = |iva: Value| {
        let mut body = valid_settings();
        body["iva_percent"] = iva;
        body
    };
    let message = details(&client, &token, iva_error(json!(16.125))).await["iva_percent"].clone();
    assert!(message.as_str().expect("texto").contains("decimales"));
    assert_eq!(
        details(&client, &token, iva_error(json!("16"))).await["iva_percent"],
        "Debe ser un número"
    );
    assert!(details(&client, &token, iva_error(json!(-1))).await["iva_percent"].is_string());
}

#[sqlx::test]
async fn settings_un_put_sin_cambios_no_emite_evento(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    put(&client, &token, valid_settings()).await;
    let events = settings_events(&pool).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["changed"].as_array().expect("lista").len(), 6);
    let (status, _) = put(&client, &token, valid_settings()).await;
    assert_eq!(status, Status::Ok);
    put(&client, &token, json!({ "business_rif": "J123456789" })).await;
    assert_eq!(settings_events(&pool).await.len(), 1);
    put(
        &client,
        &token,
        json!({ "iva_percent": 12, "business_name": "Bodega La Esquina" }),
    )
    .await;
    let events = settings_events(&pool).await;
    assert_eq!(events.len(), 2);
    assert_eq!(events[1]["changed"], json!(["iva_percent"]));
    assert_eq!(events[1]["settings"]["iva_percent"], 12);
}

#[sqlx::test]
async fn settings_el_negocio_b_no_ve_ni_cambia_la_configuracion_de_a(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    put(&client, &token_a, valid_settings()).await;
    assert_eq!(get(&client, &token_b).await["display_currency"], "USD");
    put(&client, &token_b, json!({ "business_name": "Otra", "iva_percent": 8 })).await;
    let settings_a = get(&client, &token_a).await;
    assert_eq!(
        (settings_a["business_name"].clone(), settings_a["iva_percent"].clone()),
        ("Bodega La Esquina".into(), 16.into())
    );
    assert_eq!(get(&client, &token_b).await["business_name"], "Otra");
}

#[sqlx::test]
async fn settings_put_es_idempotente(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let send = || {
        client
            .put(PATH)
            .header(support::auth::bearer(&token))
            .header(rocket::http::Header::new(
                "Idempotency-Key",
                "01938a1e-4b7c-7d00-8000-000000000009",
            ))
            .header(rocket::http::ContentType::JSON)
            .body(json!({ "iva_percent": 16 }).to_string())
            .dispatch()
    };
    assert_eq!(send().await.status(), Status::Ok);
    let replay = send().await;
    assert_eq!(replay.headers().get_one("Idempotent-Replayed"), Some("true"));
    assert_eq!(settings_events(&pool).await.len(), 1);
}

#[sqlx::test]
async fn settings_sin_sesion_responde_401(pool: PgPool) {
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    assert_eq!(client.get(PATH).dispatch().await.status(), Status::Unauthorized);
}
