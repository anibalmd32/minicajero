#![allow(clippy::unwrap_used)]

use minicajero_domain::documents::{DocType, format_document, normalize_phone, read_normalized_doc_number, read_phone};
use minicajero_domain::validation::{ValidationErrors, Validator};
use serde_json::{Map, Value, json};

fn cases(name: &str) -> Vec<Value> {
    let vectors: Value = serde_json::from_str(include_str!("vectors/documents.json")).unwrap();
    vectors[name].as_array().unwrap().clone()
}

fn read_doc(doc_type: &Value, doc_number: &Value) -> Result<String, ValidationErrors> {
    let data: Map<String, Value> = Map::new();
    let mut validator = Validator::new(&data);
    let value = read_normalized_doc_number(&mut validator, Some(doc_type), Some(doc_number));
    validator.finish().map(|()| value)
}

#[test]
fn normaliza_cedulas_y_rif() {
    for case in cases("normalized") {
        let value = read_doc(&case["doc_type"], &case["doc_number"]).unwrap();
        assert_eq!(value, case["expected"].as_str().unwrap(), "{case}");
    }
    for pair in cases("rif_distinct") {
        let left = read_doc(&json!("J"), &pair[0]).unwrap();
        assert_ne!(left, read_doc(&json!("J"), &pair[1]).unwrap());
    }
}

#[test]
fn informa_errores_de_documento() {
    for case in cases("errors") {
        let errors = read_doc(&case["doc_type"], &case["doc_number"]).unwrap_err();
        let message = errors.details.get("doc_number").unwrap();
        assert!(
            message.contains(case["contains"].as_str().unwrap()),
            "{case}: {message}"
        );
    }
}

#[test]
fn formato_de_presentacion() {
    for case in cases("format") {
        let doc_type = DocType::parse(case["doc_type"].as_str().unwrap()).unwrap();
        assert_eq!(
            format_document(doc_type, case["doc_number"].as_str().unwrap()),
            case["expected"]
        );
    }
}

#[test]
fn normaliza_telefonos() {
    for case in cases("phones") {
        let raw = case["value"].as_str().unwrap();
        assert_eq!(normalize_phone(raw), case["expected"].as_str().unwrap());
        let data = json!({ "phone": raw });
        let mut validator = Validator::new(data.as_object().unwrap());
        assert_eq!(read_phone(&mut validator).as_deref(), case["expected"].as_str());
    }
}

#[test]
fn rechaza_telefonos_invalidos() {
    for case in cases("phone_errors") {
        let data = json!({ "phone": case });
        let mut validator = Validator::new(data.as_object().unwrap());
        assert_eq!(read_phone(&mut validator), None);
        assert!(validator.finish().unwrap_err().details.contains_key("phone"), "{case}");
    }
}
