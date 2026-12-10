//! Búsqueda de clientes, igual a `parseCustomerFilter` de 1.x: `q` se divide en palabras y todas deben coincidir.
//! `V-123`, `V123` o `V 123` buscan por tipo y número de documento; una palabra numérica busca en documento y
//! teléfono; cualquier otra en nombre y apellidos sin distinguir mayúsculas ni tildes.

use minicajero_domain::documents::{only_digits, without_leading_zeros};
use minicajero_domain::text::{collapse_spaces, escape_like, is_js_whitespace, js_length, js_trim, search_key};

use crate::errors::{ApiError, ErrorDetails};
use crate::repositories::customers::SearchFilter;

const SEARCH_MAX_LENGTH: usize = 100;
const SEARCH_MAX_TERMS: usize = 6;

fn is_doc_letter(letter: char) -> bool {
    matches!(letter.to_ascii_uppercase(), 'V' | 'E' | 'J')
}

fn digits_follow(rest: &str) -> Option<usize> {
    let skipped = rest.trim_start_matches(is_js_whitespace);
    let skipped = skipped.strip_prefix(['-', '.']).unwrap_or(skipped);
    let skipped = skipped.trim_start_matches(is_js_whitespace);
    skipped
        .starts_with(|letter: char| letter.is_ascii_digit())
        .then(|| rest.len() - skipped.len())
}

/// `v 123` → `v-123`: une la letra de documento con sus dígitos (si no va pegada a otra letra o dígito).
fn join_document_prefixes(q: &str) -> String {
    let mut joined = String::with_capacity(q.len());
    let mut previous: Option<char> = None;
    let mut index = 0;
    while let Some(letter) = q[index..].chars().next() {
        index += letter.len_utf8();
        joined.push(letter);
        let starts_word = previous.is_none_or(|before| !before.is_alphabetic() && !before.is_ascii_digit());
        if is_doc_letter(letter)
            && starts_word
            && let Some(skip) = digits_follow(&q[index..])
        {
            joined.push('-');
            index += skip;
        }
        previous = Some(letter);
    }
    joined
}

fn document_digits(token: &str) -> Option<(char, String)> {
    let mut chars = token.chars();
    let letter = chars
        .next()
        .filter(|letter| is_doc_letter(*letter))?
        .to_ascii_uppercase();
    let rest = chars.as_str();
    let body = rest.strip_prefix(['-', '.']).unwrap_or(rest);
    let valid = body.starts_with(|letter: char| letter.is_ascii_digit())
        && body
            .chars()
            .all(|letter| letter.is_ascii_digit() || letter == '.' || letter == '-');
    valid.then(|| (letter, without_leading_zeros(&only_digits(body))))
}

/// `^[+d().-]*d[d().-]*$`: solo esos caracteres, algún dígito y ningún `+` después del último dígito.
fn is_numeric(token: &str) -> bool {
    let allowed = token
        .chars()
        .all(|letter| letter.is_ascii_digit() || "+().-".contains(letter));
    let last_digit = token.rfind(|letter: char| letter.is_ascii_digit());
    let last_plus = token.rfind('+');
    allowed && last_digit.is_some() && last_plus < last_digit
}

fn contains(text: &str) -> String {
    format!("%{}%", escape_like(text))
}

fn push_term(filter: &mut SearchFilter, token: &str) {
    if let Some((letter, digits)) = document_digits(token) {
        filter.doc_types.push(letter.to_string());
        filter.doc_prefixes.push(format!("{}%", escape_like(&digits)));
        filter.text_patterns.push(String::new());
        filter.doc_digits.push(String::new());
        filter.phone_digits.push(String::new());
        return;
    }
    let digits = is_numeric(token).then(|| only_digits(token));
    filter.doc_types.push(String::new());
    filter.doc_prefixes.push(String::new());
    filter.text_patterns.push(contains(&search_key(token)));
    filter.doc_digits.push(
        digits
            .as_deref()
            .map(|d| contains(&without_leading_zeros(d)))
            .unwrap_or_default(),
    );
    filter
        .phone_digits
        .push(digits.as_deref().map(contains).unwrap_or_default());
}

/// Interpreta `q` y `debtors`. 400 si `q` supera 100 caracteres.
pub fn parse_customer_filter(q: Option<&str>, debtors_only: bool) -> Result<SearchFilter, ApiError> {
    let q = collapse_spaces(js_trim(q.unwrap_or_default()));
    if js_length(&q) > SEARCH_MAX_LENGTH {
        let message = format!("Debe tener como máximo {SEARCH_MAX_LENGTH} caracteres");
        return Err(ApiError::BadRequest {
            message: "Parámetros de búsqueda inválidos".into(),
            details: Some(ErrorDetails::from([("q".to_owned(), message)])),
        });
    }
    let mut filter = SearchFilter {
        debtors_only,
        ..SearchFilter::default()
    };
    let joined = join_document_prefixes(&q);
    let tokens = joined
        .split(' ')
        .filter(|token| !token.is_empty())
        .take(SEARCH_MAX_TERMS);
    tokens.for_each(|token| push_term(&mut filter, token));
    Ok(filter)
}
