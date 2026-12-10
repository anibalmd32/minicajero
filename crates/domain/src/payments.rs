//! Abonos a facturas fiadas, iguales a `payment-conversion.ts` de 1.x: conversión entre monedas, ajuste al
//! saldo por redondeo y reparto de un abono global entre facturas (FIFO).

use crate::money::{BsCents, MoneyError, Rate, UsdCents, bs_to_usd, usd_to_bs};

/// Diferencia máxima (centavos de USD) que se absorbe al convertir un abono en Bs para saldar exacto.
pub const SETTLE_TOLERANCE_CENTS: i64 = 1;

/// Moneda en que se recibe un abono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentCurrency {
    Usd,
    Ves,
}

/// Montos de un abono en ambas monedas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaymentAmounts {
    pub usd_cents: i64,
    pub bs_cents: i64,
}

/// Parte de un abono aplicada a una factura (`index` es su posición en la lista recibida).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allocation {
    pub index: usize,
    pub amounts: PaymentAmounts,
}

/// Convierte lo recibido: en USD calcula los Bs; en Bs calcula los USD.
pub fn convert_payment(cents: i64, currency: PaymentCurrency, rate: Rate) -> Result<PaymentAmounts, MoneyError> {
    Ok(match currency {
        PaymentCurrency::Usd => PaymentAmounts {
            usd_cents: cents,
            bs_cents: usd_to_bs(UsdCents(cents), rate)?.0,
        },
        PaymentCurrency::Ves => PaymentAmounts {
            usd_cents: bs_to_usd(BsCents(cents), rate)?.0,
            bs_cents: cents,
        },
    })
}

/// Ajusta el abono al saldo: en Bs, si su equivalente queda a 1 centavo o menos del saldo, salda exacto.
/// `None` si aun así supera el saldo.
pub fn fit_to_balance(amounts: PaymentAmounts, currency: PaymentCurrency, balance: i64) -> Option<PaymentAmounts> {
    let difference = amounts.usd_cents - balance;
    if currency == PaymentCurrency::Ves && difference != 0 && difference.abs() <= SETTLE_TOLERANCE_CENTS {
        return Some(PaymentAmounts {
            usd_cents: balance,
            ..amounts
        });
    }
    (difference <= 0).then_some(amounts)
}

/// Reparte un abono entre saldos en orden: cada uno recibe hasta su saldo. En USD los Bs de cada parte salen de la
/// tasa; en Bs la última parte recibe el resto, para que la suma sea exactamente lo recibido.
pub fn allocate_fifo(
    balances: &[i64],
    amounts: PaymentAmounts,
    currency: PaymentCurrency,
    rate: Rate,
) -> Result<Vec<Allocation>, MoneyError> {
    let mut allocations = Vec::new();
    let mut remaining = amounts.usd_cents;
    for (index, balance) in balances.iter().enumerate() {
        if remaining <= 0 {
            break;
        }
        let usd = remaining.min(*balance);
        if usd <= 0 {
            continue;
        }
        let bs_cents = usd_to_bs(UsdCents(usd), rate)?.0;
        let amounts = PaymentAmounts {
            usd_cents: usd,
            bs_cents,
        };
        allocations.push(Allocation { index, amounts });
        remaining -= usd;
    }
    if currency == PaymentCurrency::Ves {
        give_rest_to_last(&mut allocations, amounts.bs_cents);
    }
    Ok(allocations)
}

fn give_rest_to_last(allocations: &mut [Allocation], received_bs: i64) {
    let Some((last, others)) = allocations.split_last_mut() else {
        return;
    };
    let allocated: i64 = others.iter().map(|allocation| allocation.amounts.bs_cents).sum();
    let rest = received_bs - allocated;
    if rest > 0 {
        last.amounts.bs_cents = rest;
    }
}
