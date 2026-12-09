use std::str::FromStr;

use super::{AMOUNT_DECIMALS, MoneyError, safe_cents};
use crate::decimal::Decimal;

/// Monto en centavos de USD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct UsdCents(pub i64);

/// Monto en céntimos de Bs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct BsCents(pub i64);

impl UsdCents {
    /// Centavos dentro del rango seguro de JavaScript.
    pub fn new(cents: i64) -> Result<Self, MoneyError> {
        safe_cents(i128::from(cents)).map(Self)
    }
}

impl BsCents {
    /// Céntimos dentro del rango seguro de JavaScript.
    pub fn new(cents: i64) -> Result<Self, MoneyError> {
        safe_cents(i128::from(cents)).map(Self)
    }
}

/// Monto decimal escrito como texto (`"10.5"`) → centavos enteros (1050), con redondeo half away from zero.
pub fn cents_from_decimal(amount: &str) -> Result<i64, MoneyError> {
    let decimal = Decimal::from_str(amount).map_err(|_| MoneyError::InvalidAmount)?;
    let scaled = decimal.to_scaled(AMOUNT_DECIMALS).ok_or(MoneyError::OutOfRange)?;
    safe_cents(scaled)
}

/// Centavos enteros (1050) → monto decimal exacto (10,5).
pub fn cents_to_decimal(cents: i64) -> Result<Decimal, MoneyError> {
    let cents = safe_cents(i128::from(cents))?;
    Ok(Decimal::from_scaled(i128::from(cents), AMOUNT_DECIMALS))
}
