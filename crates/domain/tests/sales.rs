#![allow(clippy::unwrap_used)]

use std::str::FromStr;

use minicajero_domain::money::{UsdCents, usd_to_bs};
use minicajero_domain::sales::{PricedLine, calculate_sale_snapshot};
use minicajero_domain::{MoneyError, Percent, Rate};

fn rate(text: &str) -> Rate {
    Rate::from_str(text).unwrap()
}

fn percent(text: &str) -> Percent {
    Percent::from_str(text).unwrap()
}

fn line(unit_price_usd_cents: i64, quantity: i64) -> PricedLine {
    PricedLine {
        unit_price_usd_cents,
        quantity,
    }
}

#[test]
fn bs_de_la_linea_convierte_el_monto_de_la_linea_y_no_el_precio_redondeado() {
    let snapshot = calculate_sale_snapshot(&[line(1, 10)], rate("36.15"), percent("0")).unwrap();
    let first = snapshot.lines[0];
    assert_eq!(
        (
            first.unit_price_bs_cents,
            first.line_total_usd_cents,
            first.line_total_bs_cents
        ),
        (36, 10, 362)
    );
    assert_ne!(first.line_total_bs_cents, 36 * 10);
}

#[test]
fn subtotal_bs_es_la_suma_de_las_lineas_bs() {
    let snapshot = calculate_sale_snapshot(&[line(1, 1), line(1, 1)], rate("36.5"), percent("0")).unwrap();
    let bs: Vec<i64> = snapshot.lines.iter().map(|line| line.line_total_bs_cents).collect();
    assert_eq!(bs, [37, 37]);
    assert_eq!((snapshot.subtotal_usd_cents, snapshot.subtotal_bs_cents), (2, 74));
    assert_eq!(usd_to_bs(UsdCents(2), rate("36.5")).unwrap().0, 73);
}

#[test]
fn iva_en_cada_moneda_y_total_igual_a_subtotal_mas_iva() {
    let lines = [line(1005, 1), line(1, 1), line(1, 1)];
    let snapshot = calculate_sale_snapshot(&lines, rate("36.5"), percent("16")).unwrap();
    assert_eq!(
        (
            snapshot.subtotal_usd_cents,
            snapshot.tax_usd_cents,
            snapshot.total_usd_cents
        ),
        (1007, 161, 1168)
    );
    assert_eq!(
        (
            snapshot.subtotal_bs_cents,
            snapshot.tax_bs_cents,
            snapshot.total_bs_cents
        ),
        (36_683 + 37 + 37, 5881, 36_757 + 5881)
    );
}

#[test]
fn venta_de_productos_a_precio_cero() {
    let snapshot = calculate_sale_snapshot(&[line(0, 3)], rate("40"), percent("16")).unwrap();
    assert_eq!(
        (
            snapshot.subtotal_usd_cents,
            snapshot.total_usd_cents,
            snapshot.total_bs_cents
        ),
        (0, 0, 0)
    );
}

#[test]
fn venta_mixta_de_contado_igual_a_1x() {
    let lines = [line(125, 3), line(99, 1)];
    let snapshot = calculate_sale_snapshot(&lines, rate("36.5"), percent("16")).unwrap();
    assert_eq!(snapshot.lines[0].unit_price_bs_cents, 4563);
    assert_eq!(snapshot.lines[0].line_total_bs_cents, 13_688);
    assert_eq!(snapshot.lines[1].line_total_bs_cents, 3614);
    assert_eq!(
        (
            snapshot.subtotal_usd_cents,
            snapshot.tax_usd_cents,
            snapshot.total_usd_cents
        ),
        (474, 76, 550)
    );
    assert_eq!(
        (
            snapshot.subtotal_bs_cents,
            snapshot.tax_bs_cents,
            snapshot.total_bs_cents
        ),
        (17_302, 2768, 17_302 + 2768)
    );
}

#[test]
fn un_total_fuera_del_rango_seguro_se_rechaza() {
    let huge = calculate_sale_snapshot(&[line(100_000_000, 1_000_000)], rate("1000000000"), percent("0"));
    assert_eq!(huge, Err(MoneyError::OutOfRange));
}

#[test]
fn formatos_es_ve_iguales_a_1x() {
    use minicajero_domain::money::{format_count, format_dual, format_percent, format_rate, format_usd};
    assert_eq!(format_usd(150), "$ 1,50");
    assert_eq!(format_usd(100_000), "$ 1.000,00");
    assert_eq!(format_rate(rate("36.5")), "36,50");
    assert_eq!(format_rate(rate("36.5021")), "36,5021");
    assert_eq!(format_percent(percent("16")), "16,00");
    assert_eq!(format_count(1_000_000), "1.000.000");
    assert_eq!(format_dual(31_00, 126_654, true), "Bs 1.266,54 ($ 31,00)");
    assert_eq!(format_dual(350, 14_000, false), "$ 3,50 (Bs 140,00)");
}
