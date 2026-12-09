use std::str::FromStr;

use super::{MoneyError, div_round, safe_cents};
use crate::decimal::Decimal;

/// Decimales admitidos en un porcentaje (p. ej. el IVA 16,25 %).
pub const PERCENT_DECIMALS: u32 = 2;

const PERCENT_SCALE: i128 = 100 * 10_i128.pow(PERCENT_DECIMALS);

/// Porcentaje ≥ 0 con 2 decimales, como entero escalado: 16,25 % es `Percent(1625)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Percent(i64);

impl Percent {
    pub fn from_scaled(scaled: i64) -> Result<Self, MoneyError> {
        if scaled >= 0 {
            Ok(Self(scaled))
        } else {
            Err(MoneyError::InvalidPercent)
        }
    }

    pub fn scaled(self) -> i64 {
        self.0
    }

    /// Redondea a 2 decimales y exige ≥ 0.
    pub fn from_decimal(value: &Decimal) -> Result<Self, MoneyError> {
        if value.is_negative() {
            return Err(MoneyError::InvalidPercent);
        }
        let scaled = value.to_scaled(PERCENT_DECIMALS).ok_or(MoneyError::InvalidPercent)?;
        Self::from_scaled(i64::try_from(scaled).map_err(|_| MoneyError::InvalidPercent)?)
    }

    pub fn to_decimal(self) -> Decimal {
        Decimal::from_scaled(i128::from(self.0), PERCENT_DECIMALS)
    }
}

impl FromStr for Percent {
    type Err = MoneyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let value = Decimal::from_str(text).map_err(|_| MoneyError::InvalidPercent)?;
        Self::from_decimal(&value)
    }
}

/// `percent` % de un monto en centavos, redondeado half away from zero: 16 % de 1005 = 160,8 → 161.
pub fn percent_of(cents: i64, percent: Percent) -> Result<i64, MoneyError> {
    let cents = safe_cents(i128::from(cents))?;
    let product = i128::from(cents) * i128::from(percent.scaled());
    safe_cents(div_round(product, PERCENT_SCALE))
}
