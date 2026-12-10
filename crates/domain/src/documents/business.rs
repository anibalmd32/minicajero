//! RIF y teléfono del negocio, tal como los valida la configuración de 1.x.

use super::{RIF_BODY_DIGITS, only_digits};

const RIF_LETTERS: &str = "VEJPG";
const RIF_BODY_MIN_DIGITS: usize = 5;
const PHONE_DIGITS_MIN: usize = 7;
const PHONE_LENGTH: std::ops::RangeInclusive<usize> = 7..=20;

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn split_rif_body(rest: &str) -> Option<(&str, &str)> {
    let (body, check_digit) = match rest.rsplit_once('-') {
        Some((body, check_digit)) => (body, check_digit),
        None => rest.split_at_checked(rest.len().checked_sub(1)?)?,
    };
    let body_ok = all_digits(body) && (RIF_BODY_MIN_DIGITS..=RIF_BODY_DIGITS).contains(&body.len());
    (body_ok && check_digit.len() == 1 && all_digits(check_digit)).then_some((body, check_digit))
}

/// RIF del negocio en forma canónica `L-NNNNNNNN-D` (`j1234567-8` → `J-01234567-8`). `None` si no cumple
/// `^[VEJPG]-?\d{5,8}-?\d$` (sin distinguir mayúsculas).
pub fn normalize_business_rif(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    if !RIF_LETTERS.contains(letter) {
        return None;
    }
    let rest = chars.as_str();
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let (body, check_digit) = split_rif_body(rest)?;
    Some(format!("{letter}-{body:0>RIF_BODY_DIGITS$}-{check_digit}"))
}

/// ¿Es un RIF de negocio válido?
pub fn is_business_rif(text: &str) -> bool {
    normalize_business_rif(text).is_some()
}

/// Teléfono del negocio: `+` opcional, de 7 a 20 caracteres entre dígitos, espacios y `( ) . -`,
/// y al menos 7 dígitos.
pub fn is_business_phone(text: &str) -> bool {
    let body = text.strip_prefix('+').unwrap_or(text);
    let allowed = body
        .chars()
        .all(|letter| letter.is_ascii_digit() || crate::text::is_js_whitespace(letter) || "().-".contains(letter));
    allowed && PHONE_LENGTH.contains(&body.chars().count()) && only_digits(text).len() >= PHONE_DIGITS_MIN
}
