//! Validación de clientes, igual a `validateCustomer` de 1.x.

use minicajero_domain::documents::{read_normalized_doc_number, read_phone};
use minicajero_domain::text::{collapse_spaces, js_trim, search_key, search_text};
use minicajero_domain::validation::{StringOptions, Validator};
use serde_json::{Map, Value};

use crate::errors::ApiError;
use crate::models::DocType;
use crate::repositories::customers::CustomerRecord;

const NAME_MAX_LENGTH: usize = 60;

/// Datos de un cliente ya normalizados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerData {
    pub first_name: String,
    pub last_name: String,
    pub doc_type: DocType,
    pub doc_number: String,
    pub phone: Option<String>,
}

fn has_letter(text: &str) -> bool {
    text.chars().any(char::is_alphabetic)
}

fn read_name(validator: &mut Validator<'_>, field: &str) -> String {
    let options = StringOptions {
        max: Some(NAME_MAX_LENGTH),
        pattern: Some(has_letter),
        pattern_message: Some("Debe contener letras"),
        ..StringOptions::default()
    };
    collapse_spaces(&validator.required_string(field, &options))
}

fn normalized_doc_type(body: &Map<String, Value>) -> Map<String, Value> {
    let mut data = body.clone();
    if let Some(Value::String(doc_type)) = body.get("doc_type") {
        data.insert("doc_type".into(), Value::String(js_trim(doc_type).to_uppercase()));
    }
    data
}

/// Valida y normaliza: nombres recortados y compactados (con letras, 60 como máximo), tipo de documento
/// recortado y en mayúsculas, documento normalizado y teléfono. 400 con detalle por campo.
pub fn validate_customer(body: &Map<String, Value>) -> Result<CustomerData, ApiError> {
    let data = normalized_doc_type(body);
    let mut validator = Validator::new(&data);
    let first_name = read_name(&mut validator, "first_name");
    let last_name = read_name(&mut validator, "last_name");
    let doc_type = validator.one_of("doc_type", DocType::ALL);
    let doc_number = read_normalized_doc_number(&mut validator, data.get("doc_type"), data.get("doc_number"));
    let phone = read_phone(&mut validator);
    validator.finish_with("Revisa los datos del cliente")?;
    Ok(CustomerData {
        first_name,
        last_name,
        doc_type: DocType::parse(doc_type).unwrap_or(DocType::V),
        doc_number,
        phone,
    })
}

impl CustomerData {
    /// Registro para guardar, con las claves de búsqueda y orden calculadas.
    pub fn to_record(&self) -> CustomerRecord {
        CustomerRecord {
            first_name: self.first_name.clone(),
            last_name: self.last_name.clone(),
            first_name_key: search_key(&self.first_name),
            last_name_key: search_key(&self.last_name),
            search_text: search_text(&[Some(&self.first_name), Some(&self.last_name)]),
            doc_type: self.doc_type.as_str().to_owned(),
            doc_number: self.doc_number.clone(),
            phone: self.phone.clone(),
        }
    }
}
