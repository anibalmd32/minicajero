use std::fmt;

use super::Decimal;

impl Decimal {
    /// Formato `es-VE` con separador de miles: 1000000000 → `1.000.000.000`, 0,0001 → `0,0001`.
    pub fn to_es_ve(&self) -> String {
        let (integer, fraction) = self.split_parts();
        join(self.is_negative(), &group_thousands(&integer), &fraction, ',')
    }

    fn split_parts(&self) -> (String, String) {
        let text: String = self.digits.iter().map(|digit| char::from(b'0' + digit)).collect();
        if self.is_zero() {
            return ("0".to_owned(), String::new());
        }
        if self.exponent >= 0 {
            let zeros = "0".repeat(usize::try_from(self.exponent).unwrap_or(0));
            return (text + &zeros, String::new());
        }
        let decimals = usize::try_from(self.exponent.unsigned_abs()).unwrap_or(0);
        let padded = format!("{text:0>width$}", width = decimals + 1);
        let (integer, fraction) = padded.split_at(padded.len() - decimals);
        (integer.to_owned(), fraction.to_owned())
    }
}

impl fmt::Display for Decimal {
    /// Forma canónica con punto decimal: `10.5`, `-0.0001`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (integer, fraction) = self.split_parts();
        formatter.write_str(&join(self.is_negative(), &integer, &fraction, '.'))
    }
}

fn join(negative: bool, integer: &str, fraction: &str, separator: char) -> String {
    let sign = if negative { "-" } else { "" };
    if fraction.is_empty() {
        format!("{sign}{integer}")
    } else {
        format!("{sign}{integer}{separator}{fraction}")
    }
}

fn group_thousands(integer: &str) -> String {
    let mut grouped = String::with_capacity(integer.len() + integer.len() / 3);
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    grouped
}
