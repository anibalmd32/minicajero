//! Documentos de identidad (cédula V/E y RIF J) y teléfonos de clientes.

mod business;
mod digits;
mod doc_number;
mod phone;

pub use business::{is_business_phone, is_business_rif, normalize_business_rif};
pub use digits::{only_digits, without_leading_zeros};
pub use doc_number::read_normalized_doc_number;
pub use phone::{normalize_phone, read_phone};

/// Tipos de documento de identidad admitidos.
pub const DOC_TYPES: [&str; 3] = ["V", "E", "J"];

/// Tipo de documento: cédula venezolana (V), extranjera (E) o RIF jurídico (J).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DocType {
    V,
    E,
    J,
}

impl DocType {
    /// Lee `V`, `E` o `J` (también en minúsculas).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "V" | "v" => Some(Self::V),
            "E" | "e" => Some(Self::E),
            "J" | "j" => Some(Self::J),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::V => "V",
            Self::E => "E",
            Self::J => "J",
        }
    }
}

/// Dígitos del cuerpo del RIF, sin el verificador.
pub const RIF_BODY_DIGITS: usize = 8;

/// Formato de presentación: cédula `V-12345678`, RIF `J-01234567-8`.
pub fn format_document(doc_type: DocType, doc_number: &str) -> String {
    if doc_type == DocType::J && doc_number.len() == RIF_BODY_DIGITS + 1 && doc_number.is_ascii() {
        let (body, check_digit) = doc_number.split_at(RIF_BODY_DIGITS);
        return format!("J-{body}-{check_digit}");
    }
    format!("{}-{doc_number}", doc_type.as_str())
}
