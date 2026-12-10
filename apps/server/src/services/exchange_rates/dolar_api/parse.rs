use minicajero_domain::Rate;
use minicajero_domain::dates::parse_instant;
use minicajero_domain::validation::json_decimal;
use serde_json::Value;
use time::OffsetDateTime;

/// Fuente oficial dentro de la respuesta de DolarAPI.
const OFFICIAL_SOURCE: &str = "oficial";

/// Tasa oficial publicada: Bs por USD (4 decimales) y fecha de publicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficialRate {
    pub rate: Rate,
    pub api_date: OffsetDateTime,
}

/// Fallo al consultar la API de tasas, con un mensaje apto para el operador.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct RateApiError(pub String);

impl RateApiError {
    pub fn new(message: &str) -> Self {
        Self(message.to_owned())
    }
}

fn invalid_rate() -> RateApiError {
    RateApiError::new("La API de tasas devolvió una tasa oficial inválida")
}

fn official_entry(payload: &Value) -> Result<&serde_json::Map<String, Value>, RateApiError> {
    let items = payload
        .as_array()
        .ok_or_else(|| RateApiError::new("Respuesta inesperada de la API de tasas"))?;
    items
        .iter()
        .filter_map(Value::as_object)
        .find(|item| item.get("fuente").and_then(Value::as_str) == Some(OFFICIAL_SOURCE))
        .ok_or_else(|| RateApiError::new("La API de tasas no incluye la tasa oficial"))
}

/// Extrae y valida la tasa oficial (`fuente: "oficial"`, campo `promedio`) de la respuesta de DolarAPI.
/// La tasa se redondea a 4 decimales.
pub fn parse_official_rate(payload: &Value) -> Result<OfficialRate, RateApiError> {
    let official = official_entry(payload)?;
    let average = official
        .get("promedio")
        .and_then(json_decimal)
        .ok_or_else(invalid_rate)?;
    let api_date = official
        .get("fechaActualizacion")
        .and_then(Value::as_str)
        .and_then(parse_instant)
        .ok_or_else(|| RateApiError::new("La API de tasas devolvió una fecha de actualización inválida"))?;
    let rate = Rate::from_decimal(&average).map_err(|_| invalid_rate())?;
    Ok(OfficialRate { rate, api_date })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use serde_json::json;

    use super::*;

    fn sample() -> Value {
        json!([
            { "moneda": "USD", "fuente": "oficial", "promedio": 888.8909, "fechaActualizacion": "2026-10-29T00:00:00-04:00" },
            { "moneda": "USD", "fuente": "paralelo", "promedio": 999.255881, "fechaActualizacion": "2026-10-29T19:01:29.690Z" }
        ])
    }

    fn with_official(field: &str, value: Value) -> Value {
        let mut payload = sample();
        payload[0][field] = value;
        payload
    }

    #[test]
    fn toma_el_promedio_oficial_y_la_fecha_en_utc() {
        let parsed = parse_official_rate(&sample()).unwrap();
        assert_eq!(parsed.rate.to_string(), "888.8909");
        assert_eq!(
            minicajero_domain::dates::to_iso_millis(parsed.api_date),
            "2026-10-29T04:00:00.000Z"
        );
    }

    #[test]
    fn redondea_la_tasa_a_4_decimales() {
        let parsed = parse_official_rate(&with_official("promedio", json!(36.123456))).unwrap();
        assert_eq!(parsed.rate.to_string(), "36.1235");
    }

    #[test]
    fn rechaza_respuestas_invalidas() {
        let cases = [
            (json!({}), "Respuesta inesperada"),
            (json!([sample()[1].clone()]), "no incluye la tasa oficial"),
            (with_official("promedio", Value::Null), "tasa oficial inválida"),
            (with_official("promedio", json!(0)), "tasa oficial inválida"),
            (with_official("promedio", json!("40")), "tasa oficial inválida"),
            (
                with_official("fechaActualizacion", json!("ayer")),
                "fecha de actualización inválida",
            ),
        ];
        for (payload, message) in cases {
            assert!(
                parse_official_rate(&payload).unwrap_err().0.contains(message),
                "{payload}"
            );
        }
    }
}
