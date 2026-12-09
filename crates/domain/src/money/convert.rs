use super::{BsCents, MoneyError, RATE_DECIMALS, Rate, UsdCents, safe_cents};

const RATE_SCALE: i128 = 10_i128.pow(RATE_DECIMALS);

/// Centavos USD → céntimos Bs con la tasa dada (Bs por USD). Exacto con enteros de 128 bits.
pub fn usd_to_bs(usd: UsdCents, rate: Rate) -> Result<BsCents, MoneyError> {
    let usd = safe_cents(i128::from(usd.0))?;
    let product = i128::from(usd) * i128::from(rate.scaled());
    safe_cents(div_round(product, RATE_SCALE)).map(BsCents)
}

/// Céntimos Bs → centavos USD con la tasa dada (Bs por USD). Exacto con enteros de 128 bits.
pub fn bs_to_usd(bs: BsCents, rate: Rate) -> Result<UsdCents, MoneyError> {
    let bs = safe_cents(i128::from(bs.0))?;
    let product = i128::from(bs) * RATE_SCALE;
    safe_cents(div_round(product, i128::from(rate.scaled()))).map(UsdCents)
}

/// División entera con redondeo half away from zero. `divisor` debe ser > 0.
pub fn div_round(numerator: i128, divisor: i128) -> i128 {
    let twice_divisor = divisor.unsigned_abs().saturating_mul(2);
    let rounded = numerator
        .unsigned_abs()
        .saturating_mul(2)
        .saturating_add(divisor.unsigned_abs());
    let magnitude = i128::try_from(rounded.checked_div(twice_divisor).unwrap_or(0)).unwrap_or(i128::MAX);
    if numerator < 0 { -magnitude } else { magnitude }
}
