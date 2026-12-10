use super::only_digits;
use crate::text::{is_js_whitespace, js_trim};
use crate::validation::{StringOptions, Validator};

const FIELD: &str = "phone";
const PHONE_DIGITS_MIN: usize = 7;
const PHONE_DIGITS_MAX: usize = 15;
const PHONE_MAX_LENGTH: usize = 25;
const VE_COUNTRY_CODE: &str = "58";
const VE_LOCAL_DIGITS: usize = 10;

fn is_phone_text(text: &str) -> bool {
    let body = text.strip_prefix('+').unwrap_or(text);
    !body.is_empty()
        && body
            .chars()
            .all(|letter| letter.is_ascii_digit() || is_js_whitespace(letter) || "().-".contains(letter))
}

/// Normaliza un teléfono: quita separadores y convierte los números venezolanos a formato local
/// (`+58 412-1234567` y `4121234567` → `04121234567`); los internacionales conservan el `+`.
pub fn normalize_phone(phone: &str) -> String {
    let digits = only_digits(phone);
    let international = js_trim(phone).starts_with('+') || digits.len() > VE_LOCAL_DIGITS + 1;
    if international {
        let venezuelan = digits.starts_with(VE_COUNTRY_CODE) && digits.len() == VE_COUNTRY_CODE.len() + VE_LOCAL_DIGITS;
        return if venezuelan {
            format!("0{}", &digits[VE_COUNTRY_CODE.len()..])
        } else {
            format!("+{digits}")
        };
    }
    if digits.len() == VE_LOCAL_DIGITS && !digits.starts_with('0') {
        return format!("0{digits}");
    }
    digits
}

/// Lee el teléfono opcional del campo `phone`, valida su cantidad de dígitos y lo normaliza.
pub fn read_phone(validator: &mut Validator<'_>) -> Option<String> {
    let options = StringOptions {
        max: Some(PHONE_MAX_LENGTH),
        pattern: Some(is_phone_text),
        pattern_message: Some("Teléfono inválido. Ejemplo: 0412-1234567"),
        ..StringOptions::default()
    };
    let phone = validator.optional_string(FIELD, &options)?;
    let digit_count = only_digits(&phone).len();
    if !(PHONE_DIGITS_MIN..=PHONE_DIGITS_MAX).contains(&digit_count) {
        validator.add_error(
            FIELD,
            format!("Debe tener entre {PHONE_DIGITS_MIN} y {PHONE_DIGITS_MAX} dígitos"),
        );
        return None;
    }
    Some(normalize_phone(&phone))
}
