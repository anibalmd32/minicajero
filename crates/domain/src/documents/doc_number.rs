use serde_json::Value;

use super::{DocType, RIF_BODY_DIGITS, only_digits, without_leading_zeros};
use crate::money::MAX_SAFE_CENTS;
use crate::text::{is_js_whitespace, js_length, js_trim};
use crate::validation::{REQUIRED_MESSAGE, Validator, is_blank, json_decimal};

const FIELD: &str = "doc_number";
const DOC_DIGITS_MIN: usize = 5;
const DOC_DIGITS_MAX: usize = 10;
const DOC_INPUT_MAX_LENGTH: usize = 30;
const RIF_DIGITS: usize = RIF_BODY_DIGITS + 1;
const RIF_FORMAT_MESSAGE: &str = "El RIF debe tener hasta 8 dígitos y el dígito verificador. Ejemplo: J-12345678-9";
const PATTERN_MESSAGE: &str = "Solo se admiten dígitos (puede incluir guiones o puntos). Ejemplo: 12345678";

struct ParsedDocNumber {
    prefix: Option<DocType>,
    body: String,
}

/// Lee y normaliza el número de documento: la cédula (V/E) queda en dígitos sin ceros a la izquierda
/// (`V-012.345.678` → `12345678`) y el RIF (J) en sus 9 dígitos canónicos (`J-1234567-8` → `012345678`).
/// Registra el error en `doc_number` y devuelve `""` si no es válido.
pub fn read_normalized_doc_number(
    validator: &mut Validator<'_>,
    raw_type: Option<&Value>,
    raw_number: Option<&Value>,
) -> String {
    let Some(parsed) = read_doc_number(validator, raw_number) else {
        return String::new();
    };
    let doc_type = raw_type
        .and_then(Value::as_str)
        .and_then(DocType::parse)
        .or(parsed.prefix);
    if let Some(prefix) = parsed.prefix.filter(|prefix| Some(*prefix) != doc_type) {
        let type_name = doc_type.map_or("", DocType::as_str);
        let message = format!(
            "El prefijo {} no coincide con el tipo de documento {type_name}",
            prefix.as_str()
        );
        validator.add_error(FIELD, message);
        return String::new();
    }
    let normalized = match doc_type {
        Some(DocType::J) => normalize_rif(&parsed.body).ok_or(RIF_FORMAT_MESSAGE.to_owned()),
        _ => normalize_cedula(&parsed.body),
    };
    normalized.unwrap_or_else(|message| {
        validator.add_error(FIELD, message);
        String::new()
    })
}

/// Número JSON entero, no negativo y seguro en JavaScript, como texto: `24555666.0` → `24555666`.
fn safe_integer_text(value: &Value) -> Option<String> {
    let decimal = json_decimal(value).filter(|decimal| decimal.is_integer() && !decimal.is_negative())?;
    let integer = decimal.to_scaled(0)?;
    (integer <= i128::from(MAX_SAFE_CENTS)).then(|| integer.to_string())
}

fn read_doc_number(validator: &mut Validator<'_>, raw: Option<&Value>) -> Option<ParsedDocNumber> {
    let text = match raw {
        Some(number @ Value::Number(_)) => safe_integer_text(number),
        Some(Value::String(text)) => Some(text.clone()),
        _ => None,
    };
    if is_blank(raw) || text.as_deref().is_some_and(|text| js_trim(text).is_empty()) {
        validator.add_error(FIELD, REQUIRED_MESSAGE);
        return None;
    }
    let parsed = text
        .filter(|text| js_length(text) <= DOC_INPUT_MAX_LENGTH)
        .and_then(|text| parse_pattern(js_trim(&text)));
    if parsed.is_none() {
        validator.add_error(FIELD, PATTERN_MESSAGE);
    }
    parsed
}

fn parse_pattern(text: &str) -> Option<ParsedDocNumber> {
    let first = text.chars().next()?;
    let (prefix, rest) = match DocType::parse(&first.to_string()) {
        Some(prefix) => (Some(prefix), skip_separator(&text[first.len_utf8()..])),
        None => (None, text),
    };
    let body_ok = rest.chars().next().is_some_and(|letter| letter.is_ascii_digit())
        && rest
            .chars()
            .all(|letter| letter.is_ascii_digit() || letter == '.' || letter == '-' || is_js_whitespace(letter));
    body_ok.then(|| ParsedDocNumber {
        prefix,
        body: rest.to_owned(),
    })
}

fn skip_separator(text: &str) -> &str {
    let text = text.trim_start_matches(is_js_whitespace);
    text.strip_prefix('-')
        .unwrap_or(text)
        .trim_start_matches(is_js_whitespace)
}

fn normalize_cedula(body: &str) -> Result<String, String> {
    let digits = without_leading_zeros(&only_digits(body));
    if (DOC_DIGITS_MIN..=DOC_DIGITS_MAX).contains(&digits.len()) {
        return Ok(digits);
    }
    Err(format!("Debe tener entre {DOC_DIGITS_MIN} y {DOC_DIGITS_MAX} dígitos"))
}

fn split_rif(body: &str) -> Option<(String, String)> {
    let groups: Vec<&str> = body
        .split(|letter: char| letter == '.' || letter == '-' || is_js_whitespace(letter))
        .filter(|group| !group.is_empty())
        .collect();
    if let [head @ .., last] = groups.as_slice()
        && !head.is_empty()
        && last.len() == 1
    {
        return Some((head.concat(), (*last).to_owned()));
    }
    let digits = groups.concat();
    (digits.len() == RIF_DIGITS).then(|| {
        (
            digits[..RIF_BODY_DIGITS].to_owned(),
            digits[RIF_BODY_DIGITS..].to_owned(),
        )
    })
}

fn normalize_rif(body: &str) -> Option<String> {
    let (number, check_digit) = split_rif(body)?;
    let number = without_leading_zeros(&number);
    if number == "0" || number.len() > RIF_BODY_DIGITS {
        return None;
    }
    Some(format!("{number:0>RIF_BODY_DIGITS$}{check_digit}"))
}
