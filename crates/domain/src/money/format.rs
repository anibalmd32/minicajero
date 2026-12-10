//! Montos, tasas y cantidades en formato `es-VE`, como `Intl.NumberFormat` de 1.x con agrupación siempre.

use super::{AMOUNT_DECIMALS, PERCENT_DECIMALS, Percent, RATE_DECIMALS, Rate};

fn group_thousands(digits: &str) -> String {
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    grouped
}

fn format_scaled(scaled: i128, decimals: u32, min_decimals: u32) -> String {
    let scale = 10_u128.pow(decimals);
    let magnitude = scaled.unsigned_abs();
    let integer = group_thousands(&(magnitude / scale).to_string());
    let width = usize::try_from(decimals).unwrap_or(0);
    let mut fraction = format!("{:0width$}", magnitude % scale);
    let keep = usize::try_from(min_decimals).unwrap_or(0);
    while fraction.len() > keep && fraction.ends_with('0') {
        fraction.pop();
    }
    let sign = if scaled < 0 { "-" } else { "" };
    match fraction.is_empty() {
        true => format!("{sign}{integer}"),
        false => format!("{sign}{integer},{fraction}"),
    }
}

/// Monto con 2 decimales: 150 → `1,50`; 100000 → `1.000,00`.
pub fn format_amount(cents: i64) -> String {
    format_scaled(i128::from(cents), AMOUNT_DECIMALS, AMOUNT_DECIMALS)
}

/// Monto en USD: `$ 1,50`.
pub fn format_usd(cents: i64) -> String {
    format!("$ {}", format_amount(cents))
}

/// Monto en Bs: `Bs 109,50`.
pub fn format_bs(cents: i64) -> String {
    format!("Bs {}", format_amount(cents))
}

/// Tasa con 2 a 4 decimales: `36,50`, `36,5021`.
pub fn format_rate(rate: Rate) -> String {
    format_scaled(i128::from(rate.scaled()), RATE_DECIMALS, 2)
}

/// Porcentaje con 2 decimales: `16,00`.
pub fn format_percent(percent: Percent) -> String {
    format_scaled(i128::from(percent.scaled()), PERCENT_DECIMALS, 2)
}

/// Cantidad entera con separador de miles: `1.000.000`.
pub fn format_count(count: i64) -> String {
    format_scaled(i128::from(count), 0, 0)
}

/// Ambos montos con la moneda principal primero y la otra entre paréntesis: `$ 1,00 (Bs 36,54)`.
pub fn format_dual(usd_cents: i64, bs_cents: i64, bs_first: bool) -> String {
    let (usd, bs) = (format_usd(usd_cents), format_bs(bs_cents));
    match bs_first {
        true => format!("{bs} ({usd})"),
        false => format!("{usd} ({bs})"),
    }
}
