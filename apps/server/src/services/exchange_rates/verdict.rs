//! Qué hacer con una tasa recién leída de la API frente a la última registrada.

use time::OffsetDateTime;

use crate::repositories::exchange_rates::StoredRate;

pub use crate::config::DEFAULT_RATE_MAX_JUMP_PERCENT as DEFAULT_MAX_JUMP_PERCENT;

const OLDER_MESSAGE: &str =
    "La API de tasas devolvió una tasa más antigua que la registrada. Se conserva la registrada";

/// Decisión sobre una tasa leída de la API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Mismo valor y misma fecha que la registrada: solo se anota la comprobación.
    Same,
    /// Tasa nueva: se registra.
    New,
    /// No se registra; el motivo queda en el estado de la sincronización.
    Rejected(String),
}

/// La base guarda microsegundos: sin recortar, una fecha con más precisión nunca coincidiría con la guardada.
pub fn to_stored_precision(instant: OffsetDateTime) -> OffsetDateTime {
    instant.replace_microsecond(instant.microsecond()).unwrap_or(instant)
}

fn jump_message(percent: u32) -> String {
    format!(
        "La tasa de la API cambió más de un {percent} % respecto a la registrada. Se conserva la registrada. \
         Si el cambio es real, fija una tasa manual"
    )
}

fn exceeds_jump(old_scaled: i64, new_scaled: i64, max_percent: u32) -> bool {
    let difference = (i128::from(new_scaled) - i128::from(old_scaled)).abs();
    max_percent > 0 && difference * 100 > i128::from(old_scaled) * i128::from(max_percent)
}

/// Compara la tasa leída con la última registrada. Una respuesta más antigua (caché de la API) o un salto
/// mayor que `max_jump_percent` no reemplazan la tasa con la que facturan todos los negocios en automático.
pub fn judge(latest: &StoredRate, rate_scaled: i64, api_date: OffsetDateTime, max_jump_percent: u32) -> Verdict {
    if latest.rate_scaled == rate_scaled && latest.api_date == Some(api_date) {
        return Verdict::Same;
    }
    if latest.api_date.is_some_and(|registered| api_date < registered) {
        return Verdict::Rejected(OLDER_MESSAGE.to_owned());
    }
    if exceeds_jump(latest.rate_scaled, rate_scaled, max_jump_percent) {
        return Verdict::Rejected(jump_message(max_jump_percent));
    }
    Verdict::New
}

#[cfg(test)]
mod tests {
    use time::Duration;
    use uuid::Uuid;

    use super::*;

    const DAY: i64 = 86_400;

    fn at(seconds: i64) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_800_000_000 + seconds).unwrap()
    }

    fn latest(rate_scaled: i64) -> StoredRate {
        StoredRate {
            id: Uuid::now_v7(),
            rate_scaled,
            api_date: Some(at(0)),
            created_at: at(0),
            last_checked_at: at(0),
        }
    }

    #[test]
    fn mismo_valor_y_fecha_no_es_una_tasa_nueva() {
        assert_eq!(judge(&latest(365_000), 365_000, at(0), 50), Verdict::Same);
        assert_eq!(judge(&latest(365_000), 366_000, at(0), 50), Verdict::New);
        assert_eq!(judge(&latest(365_000), 365_000, at(DAY), 50), Verdict::New);
    }

    #[test]
    fn una_respuesta_mas_antigua_se_rechaza() {
        let older = at(-DAY);
        assert!(matches!(
            judge(&latest(365_000), 360_000, older, 50),
            Verdict::Rejected(_)
        ));
    }

    #[test]
    fn un_salto_mayor_que_el_limite_se_rechaza_en_los_dos_sentidos() {
        assert_eq!(judge(&latest(1_000_000), 1_500_000, at(DAY), 50), Verdict::New);
        assert!(matches!(
            judge(&latest(1_000_000), 1_500_001, at(DAY), 50),
            Verdict::Rejected(_)
        ));
        assert_eq!(judge(&latest(1_000_000), 500_000, at(DAY), 50), Verdict::New);
        assert!(matches!(
            judge(&latest(1_000_000), 499_999, at(DAY), 50),
            Verdict::Rejected(_)
        ));
    }

    #[test]
    fn con_limite_cero_no_se_comprueba_el_salto() {
        assert_eq!(judge(&latest(1_000_000), 900_000_000, at(DAY), 0), Verdict::New);
    }

    #[test]
    fn la_fecha_se_recorta_a_microsegundos() {
        let precise = at(0) + Duration::nanoseconds(123_456_789);
        assert_eq!(to_stored_precision(precise), at(0) + Duration::microseconds(123_456));
    }
}
