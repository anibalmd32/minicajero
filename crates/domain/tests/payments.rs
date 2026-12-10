#![allow(clippy::unwrap_used)]

use std::str::FromStr;

use minicajero_domain::Rate;
use minicajero_domain::money::{BsCents, UsdCents, bs_to_usd, usd_to_bs};
use minicajero_domain::payments::{PaymentAmounts, PaymentCurrency, allocate_fifo, convert_payment, fit_to_balance};

fn rate(text: &str) -> Rate {
    Rate::from_str(text).unwrap()
}

fn amounts(usd_cents: i64, bs_cents: i64) -> PaymentAmounts {
    PaymentAmounts { usd_cents, bs_cents }
}

#[test]
fn allocate_fifo_no_reparte_mas_de_lo_abonado() {
    let parts = allocate_fifo(&[300, 300], amounts(100, 3650), PaymentCurrency::Usd, rate("36.5")).unwrap();
    assert_eq!(parts.len(), 1);
    assert_eq!((parts[0].index, parts[0].amounts), (0, amounts(100, 3650)));
}

#[test]
fn fit_to_balance_solo_tolera_la_diferencia_de_redondeo_en_bs() {
    assert_eq!(
        fit_to_balance(amounts(1001, 1), PaymentCurrency::Ves, 1000).map(|a| a.usd_cents),
        Some(1000)
    );
    assert_eq!(fit_to_balance(amounts(1001, 1), PaymentCurrency::Usd, 1000), None);
    assert_eq!(fit_to_balance(amounts(1002, 1), PaymentCurrency::Ves, 1000), None);
    assert_eq!(
        fit_to_balance(amounts(500, 1), PaymentCurrency::Ves, 1000).map(|a| a.usd_cents),
        Some(500)
    );
}

#[test]
fn convierte_usd_y_bs_con_la_tasa() {
    assert_eq!(
        convert_payment(400, PaymentCurrency::Usd, rate("36.5")).unwrap(),
        amounts(400, 14_600)
    );
    assert_eq!(
        convert_payment(10_000, PaymentCurrency::Ves, rate("40")).unwrap(),
        amounts(250, 10_000)
    );
}

#[test]
fn bs_con_redondeo_cerca_del_saldo_salda_exacto() {
    let r = rate("36.5021");
    let below = usd_to_bs(UsdCents(1000), r).unwrap().0 - 22;
    assert_eq!(bs_to_usd(BsCents(below), r).unwrap().0, 999);
    let fitted = fit_to_balance(
        convert_payment(below, PaymentCurrency::Ves, r).unwrap(),
        PaymentCurrency::Ves,
        1000,
    );
    assert_eq!(fitted, Some(amounts(1000, below)));
}

#[test]
fn en_bs_la_suma_de_las_partes_es_exactamente_lo_recibido() {
    let received = 73_013;
    let paid = convert_payment(received, PaymentCurrency::Ves, rate("36.5")).unwrap();
    let parts = allocate_fifo(&[2000, 500, 1000], paid, PaymentCurrency::Ves, rate("36.5")).unwrap();
    let bs: i64 = parts.iter().map(|part| part.amounts.bs_cents).sum();
    let usd: i64 = parts.iter().map(|part| part.amounts.usd_cents).sum();
    assert_eq!(
        (bs, usd),
        (received, bs_to_usd(BsCents(received), rate("36.5")).unwrap().0)
    );
}
