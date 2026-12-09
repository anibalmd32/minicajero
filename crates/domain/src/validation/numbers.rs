use super::checks::{count_decimals, is_missing, json_decimal, range_error};
use super::{DecimalOptions, IntegerOptions, Validator};
use crate::decimal::Decimal;
use crate::money::MAX_SAFE_CENTS;

impl Validator<'_> {
    /// Entero seguro para JavaScript dentro de los límites.
    pub fn integer(&mut self, field: &str, options: IntegerOptions) -> i64 {
        self.integer_value(field, options, false).unwrap_or_default()
    }

    /// Entero opcional.
    pub fn optional_integer(&mut self, field: &str, options: IntegerOptions) -> Option<i64> {
        self.integer_value(field, options, true)
    }

    /// Número ≥ 0 (o ≥ `min`) con límite opcional de decimales.
    pub fn non_negative_number(&mut self, field: &str, options: &DecimalOptions) -> Decimal {
        self.decimal_value(field, options, false).unwrap_or_else(Decimal::zero)
    }

    /// Número ≥ 0 opcional.
    pub fn optional_non_negative_number(&mut self, field: &str, options: &DecimalOptions) -> Option<Decimal> {
        self.decimal_value(field, options, true)
    }

    fn integer_value(&mut self, field: &str, options: IntegerOptions, optional: bool) -> Option<i64> {
        let value = self.raw(field);
        if is_missing(value) {
            return self.missing(field, optional, 0);
        }
        let integer = value.and_then(json_decimal).and_then(safe_integer);
        let Some(integer) = integer else {
            return Some(self.invalid(field, "Debe ser un número entero", 0));
        };
        let min = options.min.map(Decimal::from_integer);
        let max = options.max.map(Decimal::from_integer);
        match range_error(&Decimal::from_integer(integer), min.as_ref(), max.as_ref()) {
            Some(message) => Some(self.invalid(field, message, 0)),
            None => Some(integer),
        }
    }

    fn decimal_value(&mut self, field: &str, options: &DecimalOptions, optional: bool) -> Option<Decimal> {
        let value = self.raw(field);
        if is_missing(value) {
            return self.missing(field, optional, Decimal::zero());
        }
        let Some(number) = value.and_then(json_decimal) else {
            return Some(self.invalid(field, "Debe ser un número", Decimal::zero()));
        };
        let min = options
            .min
            .clone()
            .filter(|min| !min.is_negative())
            .unwrap_or_else(Decimal::zero);
        if let Some(message) = range_error(&number, Some(&min), options.max.as_ref()) {
            return Some(self.invalid(field, message, Decimal::zero()));
        }
        if let Some(max) = options.max_decimals.filter(|max| count_decimals(&number) > *max) {
            let message = format!("Admite como máximo {max} decimales");
            return Some(self.invalid(field, message, Decimal::zero()));
        }
        Some(number)
    }
}

fn safe_integer(value: Decimal) -> Option<i64> {
    if !value.is_integer() {
        return None;
    }
    let integer = i64::try_from(value.to_scaled(0)?).ok()?;
    (-MAX_SAFE_CENTS..=MAX_SAFE_CENTS).contains(&integer).then_some(integer)
}
