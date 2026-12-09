use std::str::FromStr;

use super::Decimal;

/// Error al leer un decimal desde texto.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Número decimal inválido")]
pub struct ParseDecimalError;

const MAX_DIGITS: usize = 512;
const MAX_EXPONENT_DIGITS: usize = 3;

impl FromStr for Decimal {
    type Err = ParseDecimalError;

    /// Lee `[-+]dígitos[.dígitos][e[-+]dígitos]`, la forma en que JSON y JavaScript escriben un número.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (negative, unsigned) = split_sign(text.trim());
        let (mantissa, exponent) = split_exponent(unsigned)?;
        let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if integer.is_empty() && fraction.is_empty() || integer.len() + fraction.len() > MAX_DIGITS {
            return Err(ParseDecimalError);
        }
        let digits = digits_of(integer)?.into_iter().chain(digits_of(fraction)?).collect();
        let fraction_len = i32::try_from(fraction.len()).map_err(|_| ParseDecimalError)?;
        Ok(Decimal::normalized(negative, digits, exponent - fraction_len))
    }
}

fn split_sign(text: &str) -> (bool, &str) {
    if let Some(rest) = text.strip_prefix('-') {
        (true, rest)
    } else {
        (false, text.strip_prefix('+').unwrap_or(text))
    }
}

fn split_exponent(text: &str) -> Result<(&str, i32), ParseDecimalError> {
    let Some((mantissa, exponent)) = text.split_once(['e', 'E']) else {
        return Ok((text, 0));
    };
    let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    let valid =
        !digits.is_empty() && digits.len() <= MAX_EXPONENT_DIGITS && digits.bytes().all(|byte| byte.is_ascii_digit());
    if !valid {
        return Err(ParseDecimalError);
    }
    let value = exponent.parse::<i32>().map_err(|_| ParseDecimalError)?;
    Ok((mantissa, value))
}

fn digits_of(text: &str) -> Result<Vec<u8>, ParseDecimalError> {
    text.bytes()
        .map(|byte| byte.is_ascii_digit().then_some(byte - b'0').ok_or(ParseDecimalError))
        .collect()
}
