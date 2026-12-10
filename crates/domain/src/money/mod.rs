//! Dinero en enteros: centavos de USD, céntimos de Bs, tasa con 4 decimales y porcentaje con 2.
//! Todo redondeo es «half away from zero» (0,5 → 1; −0,5 → −1), igual que 1.x.

mod amount;
mod convert;
mod format;
mod percent;
mod rate;

pub use amount::{BsCents, UsdCents, cents_from_decimal, cents_to_decimal};
pub use convert::{bs_to_usd, div_round, usd_to_bs};
pub use format::{format_amount, format_bs, format_count, format_dual, format_percent, format_rate, format_usd};
pub use percent::{PERCENT_DECIMALS, Percent, percent_of};
pub use rate::{RATE_DECIMALS, Rate};

/// Mayor entero que JavaScript representa sin perder precisión: 2^53 − 1.
pub const MAX_SAFE_CENTS: i64 = 9_007_199_254_740_991;

/// Decimales de un monto (centavos o céntimos).
pub const AMOUNT_DECIMALS: u32 = 2;

/// Precio máximo de un producto en USD.
pub const PRODUCT_PRICE_MAX_USD: i64 = 1_000_000;

/// Errores de las operaciones de dinero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MoneyError {
    #[error("Monto inválido")]
    InvalidAmount,
    #[error("Monto fuera de rango")]
    OutOfRange,
    #[error("Tasa inválida")]
    InvalidRate,
    #[error("Porcentaje inválido")]
    InvalidPercent,
}

/// Comprueba que un entero de centavos cabe en un `number` de JavaScript.
pub fn safe_cents(value: i128) -> Result<i64, MoneyError> {
    i64::try_from(value)
        .ok()
        .filter(|cents| (-MAX_SAFE_CENTS..=MAX_SAFE_CENTS).contains(cents))
        .ok_or(MoneyError::OutOfRange)
}
