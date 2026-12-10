//! Porcentajes y tasas exactos que la API entrega y recibe como `number` de JSON, sin pasar por coma flotante
//! en el código: el texto decimal se convierte en número JSON y se lee de vuelta desde su forma de texto.

use std::str::FromStr;

use minicajero_domain::validation::json_decimal;
use minicajero_domain::{Decimal, Percent, Rate};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Number, Value};
use ts_rs::TS;

fn serialize_decimal<S: Serializer>(value: &Decimal, serializer: S) -> Result<S::Ok, S::Error> {
    Number::from_str(&value.to_string())
        .map_err(serde::ser::Error::custom)?
        .serialize(serializer)
}

fn deserialize_decimal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Decimal, D::Error> {
    let value = Value::deserialize(deserializer)?;
    json_decimal(&value).ok_or_else(|| D::Error::custom("se esperaba un número"))
}

/// Porcentaje con 2 decimales (IVA). En JSON es un número: `16`, `12.75`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, TS)]
#[ts(export, type = "number")]
pub struct PercentValue(pub Percent);

impl Serialize for PercentValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_decimal(&self.0.to_decimal(), serializer)
    }
}

impl<'de> Deserialize<'de> for PercentValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let decimal = deserialize_decimal(deserializer)?;
        Percent::from_decimal(&decimal).map(Self).map_err(D::Error::custom)
    }
}

/// Tasa Bs por USD con 4 decimales. En JSON es un número: `36.1235`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TS)]
#[ts(export, type = "number")]
pub struct RateValue(pub Rate);

impl Serialize for RateValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_decimal(&self.0.to_decimal(), serializer)
    }
}

impl<'de> Deserialize<'de> for RateValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let decimal = deserialize_decimal(deserializer)?;
        Rate::from_decimal(&decimal).map(Self).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn porcentaje_y_tasa_viajan_como_numeros_exactos() {
        let percent = PercentValue(Percent::from_scaled(1275).unwrap());
        assert_eq!(serde_json::to_string(&percent).unwrap(), "12.75");
        assert_eq!(
            serde_json::to_string(&PercentValue(Percent::from_scaled(1600).unwrap())).unwrap(),
            "16"
        );
        let rate = RateValue(Rate::from_scaled(8_888_909).unwrap());
        assert_eq!(serde_json::to_string(&rate).unwrap(), "888.8909");
        assert_eq!(serde_json::from_str::<RateValue>("888.8909").unwrap(), rate);
        assert_eq!(serde_json::from_str::<PercentValue>("12.75").unwrap(), percent);
    }
}
