#![allow(clippy::unwrap_used)]

use minicajero_domain::product_code::normalize_product_code;
use minicajero_domain::text::{escape_like, search_key, search_text};
use serde_json::Value;

fn cases(name: &str) -> Vec<Value> {
    let vectors: Value = serde_json::from_str(include_str!("vectors/text.json")).unwrap();
    vectors[name].as_array().unwrap().clone()
}

fn text(case: &Value, key: &str) -> String {
    case[key].as_str().unwrap().to_owned()
}

#[test]
fn search_key_quita_tildes_y_mayusculas() {
    for case in cases("search_key") {
        assert_eq!(search_key(&text(&case, "value")), text(&case, "expected"));
    }
}

#[test]
fn search_text_une_las_partes_no_vacias() {
    for case in cases("search_text") {
        let parts: Vec<Option<&str>> = case["parts"].as_array().unwrap().iter().map(Value::as_str).collect();
        assert_eq!(search_text(&parts), text(&case, "expected"));
    }
}

#[test]
fn escape_like_antepone_la_barra() {
    for case in cases("escape_like") {
        assert_eq!(escape_like(&text(&case, "value")), text(&case, "expected"));
    }
}

#[test]
fn codigos_de_producto_validos_en_mayusculas() {
    for case in cases("product_code_valid") {
        let raw = case.as_str().unwrap();
        assert_eq!(
            normalize_product_code(raw),
            Some(raw.trim().to_ascii_uppercase()),
            "{raw}"
        );
    }
}

#[test]
fn codigos_de_producto_invalidos() {
    for case in cases("product_code_invalid") {
        assert_eq!(normalize_product_code(case.as_str().unwrap()), None, "{case}");
    }
}
