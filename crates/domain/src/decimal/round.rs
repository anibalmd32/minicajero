use super::Decimal;

const MAX_I128_DIGITS: usize = 38;

impl Decimal {
    /// Entero escalado a `decimals` decimales con redondeo «half away from zero»: `1.005` a 2 decimales es 101.
    /// `None` si no cabe en un `i128`.
    pub fn to_scaled(&self, decimals: u32) -> Option<i128> {
        let (magnitude, round_up) = self.scaled_magnitude(decimals)?;
        let magnitude = if round_up { magnitude.checked_add(1)? } else { magnitude };
        Some(if self.negative { -magnitude } else { magnitude })
    }

    /// El mismo decimal redondeado a `decimals` decimales (half away from zero).
    pub fn round(&self, decimals: u32) -> Option<Self> {
        Some(Self::from_scaled(self.to_scaled(decimals)?, decimals))
    }

    /// El decimal redondeado a `significant` cifras significativas, como `toPrecision` de JavaScript.
    pub fn round_significant(&self, significant: usize) -> Self {
        if significant == 0 || self.digits.len() <= significant {
            return self.clone();
        }
        let dropped = i32::try_from(self.digits.len() - significant).unwrap_or(i32::MAX);
        let mut kept = self.digits[..significant].to_vec();
        if self.digits[significant] >= 5 {
            kept = increment(kept);
        }
        Self::normalized(self.negative, kept, self.exponent.saturating_add(dropped))
    }

    fn scaled_magnitude(&self, decimals: u32) -> Option<(i128, bool)> {
        if self.is_zero() {
            return Some((0, false));
        }
        let shift = i64::from(self.exponent) + i64::from(decimals);
        if shift >= 0 {
            let zeros = u32::try_from(shift).ok()?;
            let factor = 10_i128.checked_pow(zeros)?;
            return Some((to_integer(&self.digits)?.checked_mul(factor)?, false));
        }
        let dropped = usize::try_from(-shift).ok()?;
        if dropped > self.digits.len() {
            return Some((0, false));
        }
        let kept = &self.digits[..self.digits.len() - dropped];
        Some((to_integer(kept)?, self.digits[kept.len()] >= 5))
    }
}

fn to_integer(digits: &[u8]) -> Option<i128> {
    if digits.len() > MAX_I128_DIGITS {
        return None;
    }
    digits.iter().try_fold(0_i128, |total, digit| {
        total.checked_mul(10)?.checked_add(i128::from(*digit))
    })
}

fn increment(mut digits: Vec<u8>) -> Vec<u8> {
    for digit in digits.iter_mut().rev() {
        if *digit < 9 {
            *digit += 1;
            return digits;
        }
        *digit = 0;
    }
    digits.insert(0, 1);
    digits
}
