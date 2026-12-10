#![allow(clippy::expect_used, clippy::panic, dead_code)]

mod support;

use minicajero_server::errors::ApiError;
use minicajero_server::models::DocType;
use minicajero_server::services::customers::{CustomerData, validate_customer};
use serde_json::{Value, json};
use support::customers::{juan, with};

fn validate(body: Value) -> Result<CustomerData, ApiError> {
    validate_customer(body.as_object().expect("objeto"))
}

fn details(body: Value) -> Value {
    match validate(body) {
        Err(ApiError::BadRequest { message, details }) => {
            assert_eq!(message, "Revisa los datos del cliente");
            serde_json::to_value(details).expect("detalles")
        }
        other => panic!("se esperaba 400: {other:?}"),
    }
}

fn rif(doc_number: &str) -> String {
    validate(with(juan(), json!({ "doc_type": "J", "doc_number": doc_number })))
        .expect("válido")
        .doc_number
}

#[test]
fn customers_valida_y_normaliza_nombres_documento_y_telefono() {
    let data = validate(with(juan(), json!({ "phone": "+58 (412) 123-4567" }))).expect("válido");
    let expected = CustomerData {
        first_name: "Juan Carlos".into(),
        last_name: "Pérez".into(),
        doc_type: DocType::V,
        doc_number: "12345678".into(),
        phone: Some("04121234567".into()),
    };
    assert_eq!(data, expected);
}

#[test]
fn customers_acepta_rif_con_guiones_prefijo_y_verificador() {
    let data = validate(with(juan(), json!({ "doc_type": " j ", "doc_number": "J-01234567-8" }))).expect("válido");
    assert_eq!((data.doc_type, data.doc_number.as_str()), (DocType::J, "012345678"));
    for (input, expected) in [
        ("J-1234567-8", "012345678"),
        ("012345678", "012345678"),
        ("J 41.234.567 8", "412345678"),
    ] {
        assert_eq!(rif(input), expected, "{input}");
    }
    assert_ne!(rif("J-41234567-8"), rif("J-04123456-8"));
}

#[test]
fn customers_exige_el_verificador_del_rif() {
    for doc_number in ["J-12345678", "12.345.678", "J-412345678-9", "0-0"] {
        let errors = details(with(juan(), json!({ "doc_type": "J", "doc_number": doc_number })));
        assert!(
            errors["doc_number"].as_str().expect("texto").contains("verificador"),
            "{doc_number}"
        );
    }
}

#[test]
fn customers_acepta_documento_numerico_tambien_escrito_con_decimal() {
    assert_eq!(
        validate(with(juan(), json!({ "doc_number": 24555666 })))
            .expect("válido")
            .doc_number,
        "24555666"
    );
    let decimal: Value = serde_json::from_str("24555666.0").expect("json");
    assert_eq!(
        validate(with(juan(), json!({ "doc_number": decimal })))
            .expect("válido")
            .doc_number,
        "24555666"
    );
}

#[test]
fn customers_informa_los_errores_por_campo() {
    let required = "Este campo es obligatorio";
    let expected =
        json!({ "first_name": required, "last_name": required, "doc_type": required, "doc_number": required });
    assert_eq!(details(json!({})), expected);
    let invalid = json!({ "first_name": "123", "last_name": "x".repeat(61), "doc_type": "P", "doc_number": "12a", "phone": "12" });
    let errors = details(invalid);
    let mut keys: Vec<_> = errors.as_object().expect("objeto").keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["doc_number", "doc_type", "first_name", "last_name", "phone"]);
    assert_eq!(errors["first_name"], "Debe contener letras");
}

#[test]
fn customers_rechaza_longitudes_y_prefijos_invalidos() {
    let doc_error = |doc_number: &str| details(with(juan(), json!({ "doc_number": doc_number })))["doc_number"].clone();
    assert!(doc_error("1234").as_str().expect("texto").contains("entre 5 y 10"));
    assert!(
        doc_error("12345678901")
            .as_str()
            .expect("texto")
            .contains("entre 5 y 10")
    );
    assert!(doc_error("E-12345678").as_str().expect("texto").contains("prefijo"));
}

#[test]
fn customers_los_nombres_se_recortan_como_javascript_y_tienen_60_como_maximo() {
    let data = validate(with(juan(), json!({ "first_name": "\u{FEFF}Ana\u{FEFF}" }))).expect("válido");
    assert_eq!(data.first_name, "Ana");
    assert!(validate(with(juan(), json!({ "first_name": "a".repeat(60) }))).is_ok());
    assert!(details(with(juan(), json!({ "last_name": "\u{FEFF}" })))["last_name"].is_string());
}
