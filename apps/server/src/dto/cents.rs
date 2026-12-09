use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Mayor entero que JavaScript representa sin perder precisión: 2^53 − 1.
pub const MAX_SAFE_CENTS: i64 = 9_007_199_254_740_991;

/// Monto entero en centavos (USD) o céntimos (Bs). En TypeScript es `number`:
/// solo es exacto hasta 2^53 − 1 (9.007.199.254.740.991 centavos, unos 90 billones de dólares).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(transparent)]
#[ts(export)]
pub struct Cents(pub i64);

impl Cents {
    /// Indica si el monto cabe en un `number` de JavaScript sin perder precisión.
    pub fn is_safe_for_javascript(self) -> bool {
        (-MAX_SAFE_CENTS..=MAX_SAFE_CENTS).contains(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_serializa_como_numero() {
        assert_eq!(serde_json::to_string(&Cents(1050)).unwrap(), "1050");
    }

    #[test]
    fn detecta_montos_fuera_del_rango_seguro() {
        assert!(Cents(MAX_SAFE_CENTS).is_safe_for_javascript());
        assert!(!Cents(MAX_SAFE_CENTS + 1).is_safe_for_javascript());
    }
}
