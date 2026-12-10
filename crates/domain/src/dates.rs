//! Fechas de negocio en la hora local de Venezuela (America/Caracas: UTC−4 fijo, sin horario de verano desde 2016).
//! Los filtros por día se traducen a un rango UTC para que «hoy» sea el día local del negocio.

use time::format_description::well_known::Rfc3339;
use time::{Date, Duration, Month, OffsetDateTime, UtcOffset};

/// Zona horaria del negocio.
pub const BUSINESS_TIME_ZONE: &str = "America/Caracas";

/// Desfase de la hora local respecto a UTC, en horas.
pub const BUSINESS_UTC_OFFSET_HOURS: i8 = -4;

/// Primer año admitido en una fecha de calendario, como en 1.x (JavaScript lee los años 0 a 99 como 1900 a 1999).
pub const MIN_YEAR: i32 = 100;

/// Atajos de rango de fechas: hoy, esta semana (desde el lunes) y este mes (desde el día 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateRangePreset {
    Today,
    Week,
    Month,
}

fn business_offset() -> UtcOffset {
    UtcOffset::from_hms(BUSINESS_UTC_OFFSET_HOURS, 0, 0).unwrap_or(UtcOffset::UTC)
}

/// Lee una fecha de calendario `AAAA-MM-DD`; `None` si el formato o la fecha no son válidos.
pub fn parse_local_date(value: &str) -> Option<Date> {
    let bytes = value.as_bytes();
    let shape_ok = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    if !shape_ok {
        return None;
    }
    let year = value[0..4].parse::<i32>().ok().filter(|year| *year >= MIN_YEAR)?;
    let month = Month::try_from(value[5..7].parse::<u8>().ok()?).ok()?;
    Date::from_calendar_date(year, month, value[8..10].parse::<u8>().ok()?).ok()
}

/// ¿Es una fecha de calendario válida con formato `AAAA-MM-DD`?
pub fn is_local_date(value: &str) -> bool {
    parse_local_date(value).is_some()
}

/// Instante UTC en que empieza el día local: `2026-10-29` → `2026-10-29T04:00:00Z`.
pub fn local_day_start_utc(date: Date) -> OffsetDateTime {
    date.midnight()
        .assume_offset(business_offset())
        .to_offset(UtcOffset::UTC)
}

/// Instante UTC en que empieza el día local siguiente (límite exclusivo). En el último día representable
/// (`9999-12-31`) se queda en el instante máximo en vez de desbordar.
pub fn local_day_end_utc(date: Date) -> OffsetDateTime {
    local_day_start_utc(date).saturating_add(Duration::DAY)
}

/// Día local de un instante: las 23:30 del 28 en Caracas (03:30Z del 29) pertenecen al 28.
pub fn to_local_date(instant: OffsetDateTime) -> Date {
    instant.to_offset(business_offset()).date()
}

/// Rango de días locales (ambos incluidos) de un atajo, terminando en el día local de `now`.
pub fn preset_date_range(preset: DateRangePreset, now: OffsetDateTime) -> (Date, Date) {
    let to = to_local_date(now);
    let from = match preset {
        DateRangePreset::Today => to,
        DateRangePreset::Month => to.replace_day(1).unwrap_or(to),
        DateRangePreset::Week => week_start(to),
    };
    (from, to)
}

/// Lee un instante RFC 3339 (`2026-10-29T03:30:00.000Z`).
pub fn parse_instant(value: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(value, &Rfc3339).ok()
}

/// Instante en UTC con milisegundos, igual que `toISOString` de JavaScript: `2026-10-29T04:00:00.000Z`.
pub fn to_iso_millis(instant: OffsetDateTime) -> String {
    let utc = instant.to_offset(UtcOffset::UTC);
    format!(
        "{}T{:02}:{:02}:{:02}.{:03}Z",
        format_date(utc.date()),
        utc.hour(),
        utc.minute(),
        utc.second(),
        utc.millisecond()
    )
}

/// Fecha como `AAAA-MM-DD`.
pub fn format_date(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), u8::from(date.month()), date.day())
}

/// Lunes de la semana de `date`.
pub fn week_start(date: Date) -> Date {
    date - Duration::days(i64::from(date.weekday().number_days_from_monday()))
}
