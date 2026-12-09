//! Número decimal exacto leído desde texto: `dígitos × 10^exponente`, sin coma flotante.

mod compare;
mod format;
mod parse;
mod round;

pub use parse::ParseDecimalError;

/// Número decimal exacto. Se construye desde texto (`"36.1235"`, `"1e-7"`) o desde un entero escalado.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Decimal {
    negative: bool,
    digits: Vec<u8>,
    exponent: i32,
}

impl Decimal {
    /// Cero.
    pub fn zero() -> Self {
        Self {
            negative: false,
            digits: Vec::new(),
            exponent: 0,
        }
    }

    /// `units / 10^scale`: `from_scaled(1050, 2)` es 10,5.
    pub fn from_scaled(units: i128, scale: u32) -> Self {
        let digits = units
            .unsigned_abs()
            .to_string()
            .bytes()
            .map(|byte| byte - b'0')
            .collect();
        let exponent = i32::try_from(scale).map_or(i32::MIN, |scale| -scale);
        Self::normalized(units < 0, digits, exponent)
    }

    /// Entero `units`.
    pub fn from_integer(units: i64) -> Self {
        Self::from_scaled(i128::from(units), 0)
    }

    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    pub fn is_negative(&self) -> bool {
        self.negative && !self.is_zero()
    }

    pub fn is_integer(&self) -> bool {
        self.exponent >= 0
    }

    /// Cantidad de decimales significativos: 10,50 tiene 1.
    pub fn decimals(&self) -> u32 {
        if self.exponent >= 0 {
            0
        } else {
            self.exponent.unsigned_abs()
        }
    }

    /// Valor absoluto.
    pub fn abs(&self) -> Self {
        Self {
            negative: false,
            ..self.clone()
        }
    }

    fn normalized(negative: bool, mut digits: Vec<u8>, mut exponent: i32) -> Self {
        let leading = digits.iter().take_while(|digit| **digit == 0).count();
        digits.drain(..leading);
        while digits.last() == Some(&0) {
            digits.pop();
            exponent = exponent.saturating_add(1);
        }
        if digits.is_empty() {
            return Self::zero();
        }
        Self {
            negative,
            digits,
            exponent,
        }
    }
}
