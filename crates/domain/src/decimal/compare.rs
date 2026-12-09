use std::cmp::Ordering;

use super::Decimal;

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => compare_magnitude(other, self),
            (false, false) => compare_magnitude(self, other),
        }
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_magnitude(left: &Decimal, right: &Decimal) -> Ordering {
    match (left.is_zero(), right.is_zero()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => integer_digits(left)
            .cmp(&integer_digits(right))
            .then_with(|| compare_digits(&left.digits, &right.digits)),
    }
}

fn integer_digits(value: &Decimal) -> i64 {
    i64::from(value.exponent) + i64::try_from(value.digits.len()).unwrap_or(i64::MAX)
}

fn compare_digits(left: &[u8], right: &[u8]) -> Ordering {
    let digit_at = |digits: &[u8], index: usize| digits.get(index).copied().unwrap_or(0);
    (0..left.len().max(right.len()))
        .map(|index| digit_at(left, index).cmp(&digit_at(right, index)))
        .find(|ordering| ordering.is_ne())
        .unwrap_or(Ordering::Equal)
}
