#![allow(clippy::unwrap_used)]

use minicajero_domain::money::{bs_to_usd, usd_to_bs};
use minicajero_domain::{BsCents, Rate, UsdCents};
use rand::{RngExt, SeedableRng, rngs::StdRng};

const CASES: usize = 10_000;
const RATE_SCALE: i128 = 10_000;
const MAX_AMOUNT: i64 = 100_000_000_000;
const MAX_RATE_SCALED: i64 = 100_000_000_000;

fn reference_div_round(numerator: i128, divisor: i128) -> i128 {
    let quotient = numerator.abs() / divisor;
    let remainder = numerator.abs() % divisor;
    let magnitude = if remainder * 2 >= divisor {
        quotient + 1
    } else {
        quotient
    };
    numerator.signum() * magnitude
}

#[test]
fn diez_mil_conversiones_coinciden_con_enteros_de_128_bits() {
    let mut rng = StdRng::seed_from_u64(20_261_209);
    for _ in 0..CASES {
        let amount = rng.random_range(-MAX_AMOUNT..=MAX_AMOUNT);
        let scaled_rate = rng.random_range(1..=MAX_RATE_SCALED);
        let rate = Rate::from_scaled(scaled_rate).unwrap();
        let expected_bs = reference_div_round(i128::from(amount) * i128::from(scaled_rate), RATE_SCALE);
        let expected_usd = reference_div_round(i128::from(amount) * RATE_SCALE, i128::from(scaled_rate));
        match usd_to_bs(UsdCents(amount), rate) {
            Ok(bs) => assert_eq!(i128::from(bs.0), expected_bs, "{amount} × {scaled_rate}"),
            Err(_) => assert!(expected_bs.abs() > 9_007_199_254_740_991),
        }
        let usd = bs_to_usd(BsCents(amount), rate).unwrap();
        assert_eq!(i128::from(usd.0), expected_usd, "{amount} / {scaled_rate}");
    }
}
