//! Términos de búsqueda de facturas: `#12` o `12` (número de factura o documento), `V-123` (documento por
//! prefijo) o texto (nombre del cliente sin mayúsculas ni tildes). Se envían a SQL como un arreglo JSON.

use minicajero_domain::documents::{only_digits, without_leading_zeros};
use minicajero_domain::text::{escape_like, search_key};
use serde_json::{Value, json};

use crate::services::customers::join_document_prefixes;

const SEARCH_MAX_TERMS: usize = 6;

fn search_number(token: &str) -> Option<String> {
    let digits = token.strip_prefix('#').unwrap_or(token);
    let valid = (1..=15).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit());
    valid.then(|| without_leading_zeros(digits))
}

fn search_document(token: &str) -> Option<(String, String)> {
    let mut chars = token.chars();
    let letter = chars.next().map(|letter| letter.to_ascii_uppercase());
    let letter = letter.filter(|letter| matches!(letter, 'V' | 'E' | 'J'))?;
    let rest = chars.as_str();
    let body = rest.strip_prefix(['-', '.']).unwrap_or(rest);
    let valid = body.starts_with(|c: char| c.is_ascii_digit())
        && body.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-');
    valid.then(|| (letter.to_string(), without_leading_zeros(&only_digits(body))))
}

fn term(token: &str) -> Value {
    if let Some(digits) = search_number(token) {
        let number: i64 = digits.parse().unwrap_or_default();
        return json!({ "kind": "number", "num": number, "pattern": format!("%{}%", escape_like(&digits)) });
    }
    if let Some((doc_type, digits)) = search_document(token) {
        return json!({ "kind": "document", "doc_type": doc_type, "pattern": format!("{}%", escape_like(&digits)) });
    }
    json!({ "kind": "text", "pattern": format!("%{}%", escape_like(&search_key(token))) })
}

/// Términos del texto ya recortado y compactado (como máximo 6).
pub fn search_terms(q: &str) -> Value {
    let joined = join_document_prefixes(q);
    let tokens = joined.split(' ').filter(|token| !token.is_empty());
    Value::Array(tokens.take(SEARCH_MAX_TERMS).map(term).collect())
}
