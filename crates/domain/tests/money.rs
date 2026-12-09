#![allow(clippy::unwrap_used)]

use std::str::FromStr;

use minicajero_domain::money::{bs_to_usd, cents_from_decimal, cents_to_decimal, percent_of, usd_to_bs};
use minicajero_domain::{BsCents, Decimal, Percent, Rate, UsdCents};
use serde_json::Value;

fn vectors() -> Value {
    serde_json::from_str(include_str!("vectors/money.json")).unwrap()
}

fn cases(name: &str) -> Vec<Value> {
    vectors()[name].as_array().unwrap().clone()
}

fn text(case: &Value, key: &str) -> String {
    case[key].as_str().unwrap().to_owned()
}

fn int(case: &Value, key: &str) -> i64 {
    case[key].as_i64().unwrap()
}

#[test]
fn convierte_sin_ruido_de_coma_flotante() {
    for case in cases("to_cents") {
        assert_eq!(
            cents_from_decimal(&text(&case, "amount")),
            Ok(int(&case, "cents")),
            "{case}"
        );
    }
    for case in cases("to_cents_invalid") {
        assert!(cents_from_decimal(case.as_str().unwrap()).is_err(), "{case}");
    }
}

#[test]
fn ida_y_vuelta() {
    for case in cases("from_cents") {
        let expected = Decimal::from_str(&text(&case, "amount")).unwrap();
        assert_eq!(cents_to_decimal(int(&case, "cents")), Ok(expected));
    }
}

#[test]
fn redondea_half_away_from_zero() {
    for case in cases("round_to") {
        let value = Decimal::from_str(&text(&case, "value")).unwrap();
        let decimals = u32::try_from(int(&case, "decimals")).unwrap();
        assert_eq!(value.round(decimals).unwrap().to_string(), text(&case, "expected"));
    }
}

#[test]
fn tasa_a_4_decimales_y_mayor_que_cero() {
    for case in cases("normalize_rate") {
        let rate = Rate::from_str(&text(&case, "rate")).ok().map(|rate| rate.to_string());
        assert_eq!(rate.as_deref(), case["expected"].as_str(), "{case}");
    }
}

#[test]
fn usd_a_bs() {
    for case in cases("usd_to_bs") {
        let rate = Rate::from_str(&text(&case, "rate")).unwrap();
        let bs = usd_to_bs(UsdCents(int(&case, "usd")), rate).unwrap();
        assert_eq!(bs, BsCents(int(&case, "bs")), "{case}");
    }
}

#[test]
fn bs_a_usd() {
    for case in cases("bs_to_usd") {
        let rate = Rate::from_str(&text(&case, "rate")).unwrap();
        let usd = bs_to_usd(BsCents(int(&case, "bs")), rate).unwrap();
        assert_eq!(usd, UsdCents(int(&case, "usd")), "{case}");
    }
}

#[test]
fn porcentaje_de_un_monto() {
    for case in cases("percent_of") {
        let percent = Percent::from_str(&text(&case, "percent")).unwrap();
        assert_eq!(
            percent_of(int(&case, "cents"), percent),
            Ok(int(&case, "expected")),
            "{case}"
        );
    }
    for case in cases("percent_invalid") {
        assert!(Percent::from_str(case.as_str().unwrap()).is_err());
    }
}

#[test]
fn rechaza_montos_fuera_del_rango_seguro() {
    let rate = Rate::from_str("1000").unwrap();
    assert!(usd_to_bs(UsdCents(9_007_199_254_740_991), rate).is_err());
    assert!(UsdCents::new(9_007_199_254_740_992).is_err());
    assert!(Rate::from_scaled(0).is_err());
}
