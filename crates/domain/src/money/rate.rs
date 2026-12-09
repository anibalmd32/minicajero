use std::fmt;
use std::str::FromStr;

use super::MoneyError;
use crate::decimal::Decimal;

/// Decimales admitidos en la tasa de cambio.
pub const RATE_DECIMALS: u32 = 4;

/// Tasa Bs por USD con 4 decimales, guardada como entero escalado: 36,1235 es `Rate(361235)`. Siempre > 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rate(i64);

impl Rate {
    /// Tasa desde su entero escalado por 10^4.
    pub fn from_scaled(scaled: i64) -> Result<Self, MoneyError> {
        if scaled > 0 {
            Ok(Self(scaled))
        } else {
            Err(MoneyError::InvalidRate)
        }
    }

    /// Entero escalado por 10^4.
    pub fn scaled(self) -> i64 {
        self.0
    }

    /// La tasa como decimal exacto.
    pub fn to_decimal(self) -> Decimal {
        Decimal::from_scaled(i128::from(self.0), RATE_DECIMALS)
    }

    /// Normaliza a 4 decimales y exige > 0, como `normalizeRate` de 1.x.
    pub fn from_decimal(value: &Decimal) -> Result<Self, MoneyError> {
        if value.is_negative() || value.is_zero() {
            return Err(MoneyError::InvalidRate);
        }
        let scaled = value.to_scaled(RATE_DECIMALS).ok_or(MoneyError::InvalidRate)?;
        Self::from_scaled(i64::try_from(scaled).map_err(|_| MoneyError::InvalidRate)?)
    }
}

impl FromStr for Rate {
    type Err = MoneyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let value = Decimal::from_str(text).map_err(|_| MoneyError::InvalidRate)?;
        Self::from_decimal(&value)
    }
}

impl fmt::Display for Rate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.to_decimal().fmt(formatter)
    }
}
