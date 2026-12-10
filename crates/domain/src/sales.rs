//! Snapshot de montos de una venta, igual que `calculateSaleSnapshot` de 1.x. Todo redondeo es half away from
//! zero, al céntimo:
//! - USD: línea = precio × cantidad; subtotal = Σ líneas; IVA = round(subtotal × iva %); total = subtotal + IVA.
//! - Bs del precio unitario: round(precio × tasa) (solo informativo).
//! - Bs de cada línea: round(línea USD × tasa), no el precio unitario ya redondeado por la cantidad.
//! - subtotal Bs = Σ líneas Bs; IVA Bs = round(subtotal Bs × iva %); total Bs = subtotal Bs + IVA Bs.

use crate::money::{MoneyError, Percent, Rate, UsdCents, percent_of, safe_cents, usd_to_bs};

/// Producto vendido: precio unitario en centavos de USD y cantidad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PricedLine {
    pub unit_price_usd_cents: i64,
    pub quantity: i64,
}

/// Línea con sus montos fijados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotLine {
    pub quantity: i64,
    pub unit_price_usd_cents: i64,
    pub unit_price_bs_cents: i64,
    pub line_total_usd_cents: i64,
    pub line_total_bs_cents: i64,
}

/// Montos de una venta: líneas y totales en USD y Bs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleSnapshot {
    pub lines: Vec<SnapshotLine>,
    pub subtotal_usd_cents: i64,
    pub tax_usd_cents: i64,
    pub total_usd_cents: i64,
    pub subtotal_bs_cents: i64,
    pub tax_bs_cents: i64,
    pub total_bs_cents: i64,
}

fn to_bs(cents: i64, rate: Rate) -> Result<i64, MoneyError> {
    usd_to_bs(UsdCents(cents), rate).map(|bs| bs.0)
}

fn snapshot_line(line: PricedLine, rate: Rate) -> Result<SnapshotLine, MoneyError> {
    let line_total = safe_cents(i128::from(line.unit_price_usd_cents) * i128::from(line.quantity))?;
    Ok(SnapshotLine {
        quantity: line.quantity,
        unit_price_usd_cents: line.unit_price_usd_cents,
        unit_price_bs_cents: to_bs(line.unit_price_usd_cents, rate)?,
        line_total_usd_cents: line_total,
        line_total_bs_cents: to_bs(line_total, rate)?,
    })
}

fn sum(values: impl Iterator<Item = i64>) -> Result<i64, MoneyError> {
    safe_cents(values.map(i128::from).sum())
}

/// Calcula el snapshot con la tasa (Bs por USD) y el IVA dados. `OutOfRange` si algún monto supera el rango
/// seguro de JavaScript.
pub fn calculate_sale_snapshot(lines: &[PricedLine], rate: Rate, tax: Percent) -> Result<SaleSnapshot, MoneyError> {
    let lines = lines
        .iter()
        .map(|line| snapshot_line(*line, rate))
        .collect::<Result<Vec<_>, _>>()?;
    let subtotal_usd = sum(lines.iter().map(|line| line.line_total_usd_cents))?;
    let subtotal_bs = sum(lines.iter().map(|line| line.line_total_bs_cents))?;
    let tax_usd = percent_of(subtotal_usd, tax)?;
    let tax_bs = percent_of(subtotal_bs, tax)?;
    Ok(SaleSnapshot {
        lines,
        subtotal_usd_cents: subtotal_usd,
        tax_usd_cents: tax_usd,
        total_usd_cents: safe_cents(i128::from(subtotal_usd) + i128::from(tax_usd))?,
        subtotal_bs_cents: subtotal_bs,
        tax_bs_cents: tax_bs,
        total_bs_cents: safe_cents(i128::from(subtotal_bs) + i128::from(tax_bs))?,
    })
}
