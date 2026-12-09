#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::str::FromStr;

use minicajero_domain::Decimal;
use minicajero_domain::validation::{DecimalOptions, IntegerOptions, StringOptions, Validator, count_decimals};
use serde_json::{Map, Value};

fn vectors() -> Value {
    serde_json::from_str(include_str!("vectors/validation.json")).unwrap()
}

fn object(name: &str) -> Map<String, Value> {
    vectors()[name].as_object().unwrap().clone()
}

fn details(name: &str) -> BTreeMap<String, String> {
    serde_json::from_value(vectors()[name].clone()).unwrap()
}

fn two_decimals() -> DecimalOptions {
    DecimalOptions {
        max_decimals: Some(2),
        ..DecimalOptions::default()
    }
}

const MIN_ZERO: IntegerOptions = IntegerOptions {
    min: Some(0),
    max: None,
};

#[test]
fn datos_validos() {
    let data = object("valid");
    let mut v = Validator::new(&data);
    assert_eq!(v.required_string("nombre", &StringOptions::max(10)), "Ana");
    assert_eq!(v.optional_string("tel", &StringOptions::default()), None);
    assert_eq!(v.integer("stock", MIN_ZERO), 3);
    assert_eq!(v.optional_integer("falta", IntegerOptions::default()), None);
    assert_eq!(v.non_negative_number("precio", &two_decimals()).to_string(), "10.5");
    assert_eq!(v.one_of("tipo", &["V", "E", "J"]), "V");
    assert!(v.boolean("activo"));
    assert!(v.finish().is_ok());
}

#[test]
fn acumula_errores_por_campo() {
    let data = object("invalid");
    let mut v = Validator::new(&data);
    v.required_string("nombre", &StringOptions::default());
    v.integer("stock", IntegerOptions::default());
    v.integer("neg", MIN_ZERO);
    v.non_negative_number("precio", &two_decimals());
    v.one_of("tipo", &["V", "E", "J"]);
    v.boolean("activo");
    v.required_string("texto", &StringOptions::default());
    v.non_negative_number("ausente", &DecimalOptions::default());
    let errors = v.finish().unwrap_err();
    assert_eq!(errors.message, "Hay datos inválidos en el formulario");
    assert_eq!(errors.details, details("invalid_details"));
}

#[test]
fn non_negative_number_rechaza_negativos_y_no_numericos() {
    let data = object("non_negative");
    let mut v = Validator::new(&data);
    for field in ["a", "b", "c"] {
        v.non_negative_number(field, &DecimalOptions::default());
    }
    let fields: Vec<String> = v.finish().unwrap_err().details.into_keys().collect();
    assert_eq!(fields, ["a", "b", "c"]);
}

#[test]
fn limites_de_rango_con_formato_es_ve() {
    let data = object("ranges");
    let mut v = Validator::new(&data);
    let low = DecimalOptions {
        min: Some(Decimal::from_str("0.0001").unwrap()),
        ..DecimalOptions::default()
    };
    let high = DecimalOptions {
        max: Some(Decimal::from_integer(1_000_000_000)),
        ..DecimalOptions::default()
    };
    v.non_negative_number("bajo", &low);
    v.non_negative_number("alto", &high);
    assert_eq!(v.finish().unwrap_err().details, details("ranges_details"));
}

#[test]
fn longitudes_y_patron() {
    let data = object("lengths");
    let mut v = Validator::new(&data);
    v.required_string("a", &StringOptions::max(5));
    let digits = StringOptions {
        pattern: Some(|text| text.chars().all(|letter| letter.is_ascii_digit())),
        pattern_message: Some("Solo dígitos"),
        ..StringOptions::default()
    };
    v.required_string("b", &digits);
    assert_eq!(v.finish().unwrap_err().details, details("lengths_details"));
}

#[test]
fn cuenta_decimales_sin_ruido_binario() {
    for case in vectors()["count_decimals"].as_array().unwrap() {
        let value = Decimal::from_str(case["value"].as_str().unwrap()).unwrap();
        assert_eq!(
            i64::from(count_decimals(&value)),
            case["decimals"].as_i64().unwrap(),
            "{case}"
        );
    }
}
