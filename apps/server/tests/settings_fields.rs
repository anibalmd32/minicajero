#![allow(clippy::expect_used, dead_code)]

mod support;

use serde_json::json;
use sqlx::PgPool;
use support::settings::{details, get, put, setup};

#[sqlx::test]
async fn settings_valores_por_defecto_iva_0_usd_y_stock_bajo_5(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let expected = json!({
        "business_name": "Bodega La Esquina", "business_rif": "", "business_address": "", "business_phone": "",
        "iva_percent": 0, "display_currency": "USD", "low_stock_threshold": 5
    });
    assert_eq!(get(&client, &token).await, expected);
}

#[sqlx::test]
async fn settings_se_cambia_solo_la_moneda_o_el_iva(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    assert_eq!(
        put(&client, &token, json!({ "display_currency": "VES" })).await.1["display_currency"],
        "VES"
    );
    assert_eq!(
        put(&client, &token, json!({ "iva_percent": 16 })).await.1["iva_percent"],
        16
    );
    let settings = get(&client, &token).await;
    assert_eq!(
        (settings["display_currency"].clone(), settings["iva_percent"].clone()),
        ("VES".into(), 16.into())
    );
}

#[sqlx::test]
async fn settings_solo_se_validan_los_campos_enviados(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let errors = details(&client, &token, json!({ "iva_percent": -1 })).await;
    assert_eq!(
        errors.as_object().expect("objeto").keys().collect::<Vec<_>>(),
        ["iva_percent"]
    );
    let errors = details(&client, &token, json!({ "business_name": "" })).await;
    assert_eq!(errors["business_name"], "Este campo es obligatorio");
    assert!(details(&client, &token, json!({ "display_currency": null })).await["display_currency"].is_string());
}

#[sqlx::test]
async fn settings_normaliza_el_rif(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    for rif in ["j123456789", "J-123456789", "J12345678-9", "j-12345678-9"] {
        assert_eq!(
            put(&client, &token, json!({ "business_rif": rif })).await.1["business_rif"],
            "J-12345678-9"
        );
    }
    assert_eq!(
        put(&client, &token, json!({ "business_rif": "v-5123456-7" })).await.1["business_rif"],
        "V-05123456-7"
    );
    for rif in ["J-1234", "J-1234567890"] {
        assert!(details(&client, &token, json!({ "business_rif": rif })).await["business_rif"].is_string());
    }
}

#[sqlx::test]
async fn settings_el_telefono_exige_7_digitos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    for phone in ["((((((((", "12-34-56"] {
        assert!(details(&client, &token, json!({ "business_phone": phone })).await["business_phone"].is_string());
    }
    let phone = "+58 (412) 123.45.67";
    assert_eq!(
        put(&client, &token, json!({ "business_phone": phone })).await.1["business_phone"],
        phone
    );
}

#[sqlx::test]
async fn settings_umbral_de_stock_bajo_entero_entre_0_y_un_millon(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    assert_eq!(
        put(&client, &token, json!({ "low_stock_threshold": 0 })).await.1["low_stock_threshold"],
        0
    );
    assert_eq!(
        put(&client, &token, json!({ "low_stock_threshold": 12 })).await.1["low_stock_threshold"],
        12
    );
    for threshold in [json!(-1), json!(2.5), json!("3"), json!(1_000_001)] {
        let errors = details(&client, &token, json!({ "low_stock_threshold": threshold })).await;
        assert!(errors["low_stock_threshold"].is_string());
    }
    assert_eq!(get(&client, &token).await["low_stock_threshold"], 12);
}
