#![allow(clippy::unwrap_used)]

use minicajero_domain::documents::read_normalized_doc_number;
use minicajero_domain::product_code::normalize_product_code;
use minicajero_domain::text::{collapse_spaces, search_text};
use minicajero_domain::validation::{StringOptions, Validator};
use serde_json::{Map, Value, json};

fn object(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

fn doc_number(raw: Value) -> Result<String, String> {
    let data = object(json!({ "doc_type": "V", "doc_number": raw }));
    let mut validator = Validator::new(&data);
    let number = read_normalized_doc_number(&mut validator, data.get("doc_type"), data.get("doc_number"));
    validator
        .finish()
        .map(|_| number)
        .map_err(|errors| errors.details["doc_number"].clone())
}

#[test]
fn un_documento_numerico_entero_se_acepta_aunque_venga_como_decimal() {
    let raw: Value = serde_json::from_str("24555666.0").unwrap();
    assert_eq!(doc_number(raw), Ok("24555666".to_owned()));
    assert_eq!(doc_number(json!(24555666)), Ok("24555666".to_owned()));
    assert!(doc_number(json!(24555666.5)).is_err());
    assert!(doc_number(json!(-24555666)).is_err());
}

#[test]
fn los_textos_se_recortan_como_en_javascript() {
    let data = object(json!({ "name": "\u{FEFF} Ana \u{FEFF}", "blank": "\u{FEFF}", "nel": "\u{85}" }));
    let mut validator = Validator::new(&data);
    assert_eq!(validator.required_string("name", &StringOptions::default()), "Ana");
    assert_eq!(validator.required_string("blank", &StringOptions::default()), "");
    assert_eq!(validator.required_string("nel", &StringOptions::default()), "\u{85}");
    let errors = validator.finish().unwrap_err();
    assert!(errors.details.contains_key("blank"));
    assert!(!errors.details.contains_key("nel"));
}

#[test]
fn espacios_compactados_y_codigos_con_bom() {
    assert_eq!(collapse_spaces("a\u{FEFF}\u{FEFF}b\u{85}c"), "a b\u{85}c");
    assert_eq!(search_text(&[Some("\u{FEFF}Piña "), Some("jp-01")]), "pina jp-01");
    assert_eq!(
        normalize_product_code("\u{FEFF}abc-1\u{FEFF}").as_deref(),
        Some("ABC-1")
    );
    assert_eq!(normalize_product_code("\u{85}abc-1"), None);
}

fn rif(raw: &str) -> Result<String, String> {
    let data = object(json!({ "doc_type": "J", "doc_number": raw }));
    let mut validator = Validator::new(&data);
    let number = read_normalized_doc_number(&mut validator, data.get("doc_type"), data.get("doc_number"));
    validator
        .finish()
        .map(|_| number)
        .map_err(|errors| errors.details["doc_number"].clone())
}

#[test]
fn un_rif_con_bom_entre_los_digitos_se_separa_como_en_javascript() {
    assert_eq!(rif("J-1234\u{FEFF}567-8").unwrap(), "012345678");
    assert_eq!(rif("12345\u{FEFF}6").unwrap(), "000123456");
    assert!(rif("123456\u{FEFF}-").is_err());
}

#[test]
fn un_texto_con_el_caracter_nulo_se_rechaza() {
    let data = object(json!({ "name": "Ana\u{0}" }));
    let mut validator = Validator::new(&data);
    validator.required_string("name", &StringOptions::default());
    let errors = validator.finish().unwrap_err();
    assert_eq!(errors.details["name"], "Contiene caracteres no permitidos");
}
