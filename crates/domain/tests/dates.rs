#![allow(clippy::unwrap_used)]

use minicajero_domain::dates::{
    DateRangePreset, format_date, is_local_date, local_day_end_utc, local_day_start_utc, parse_instant,
    parse_local_date, preset_date_range, to_iso_millis, to_local_date,
};
use serde_json::Value;

fn cases(name: &str) -> Vec<Value> {
    let vectors: Value = serde_json::from_str(include_str!("vectors/dates.json")).unwrap();
    vectors[name].as_array().unwrap().clone()
}

fn text(case: &Value, key: &str) -> String {
    case[key].as_str().unwrap().to_owned()
}

#[test]
fn valida_fechas_de_calendario() {
    for case in cases("is_local_date") {
        assert_eq!(
            is_local_date(&text(&case, "value")),
            case["valid"].as_bool().unwrap(),
            "{case}"
        );
    }
}

#[test]
fn el_dia_local_va_de_las_04z_a_las_04z_del_dia_siguiente() {
    for case in cases("day_bounds") {
        let date = parse_local_date(&text(&case, "date")).unwrap();
        assert_eq!(to_iso_millis(local_day_start_utc(date)), text(&case, "start"));
        assert_eq!(to_iso_millis(local_day_end_utc(date)), text(&case, "end"));
    }
}

#[test]
fn el_ultimo_dia_representable_no_desborda() {
    let last = parse_local_date("9999-12-31").unwrap();
    assert!(local_day_end_utc(last) > local_day_start_utc(last));
}

#[test]
fn rechaza_los_anos_que_javascript_lee_como_1900() {
    assert!(!is_local_date("0099-12-31"));
    assert!(is_local_date("0100-01-01"));
}

#[test]
fn una_venta_a_las_2330_pertenece_a_ese_dia() {
    for case in cases("to_local_date") {
        let instant = parse_instant(&text(&case, "instant")).unwrap();
        assert_eq!(format_date(to_local_date(instant)), text(&case, "date"));
    }
}

#[test]
fn rechaza_fechas_invalidas() {
    for case in cases("invalid_dates") {
        assert!(parse_local_date(case.as_str().unwrap()).is_none());
    }
    for case in cases("invalid_instants") {
        assert!(parse_instant(case.as_str().unwrap()).is_none());
    }
}

#[test]
fn atajos_de_rango_en_el_dia_local() {
    for case in cases("presets") {
        let preset = match text(&case, "preset").as_str() {
            "today" => DateRangePreset::Today,
            "week" => DateRangePreset::Week,
            _ => DateRangePreset::Month,
        };
        let (from, to) = preset_date_range(preset, parse_instant(&text(&case, "now")).unwrap());
        assert_eq!(
            (format_date(from), format_date(to)),
            (text(&case, "from"), text(&case, "to")),
            "{case}"
        );
    }
}
