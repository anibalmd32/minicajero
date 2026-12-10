//! Serie de ventas por día local, igual a `dashboard.series.ts` de 1.x.

use minicajero_domain::dates::format_date;
use time::{Date, Duration};

use crate::dto::cents::Cents;
use crate::dto::dashboard::{DailySales, SalesTotals};
use crate::repositories::dashboard::DailySalesRow;

/// Días que abarca la gráfica de ventas recientes (incluido hoy).
pub const RECENT_SALES_DAYS: i64 = 7;

/// Días locales desde `days - 1` días antes de `today` hasta `today`, en orden.
pub fn recent_local_dates(today: Date, days: i64) -> Vec<Date> {
    (0..days).rev().map(|back| today - Duration::days(back)).collect()
}

/// Suma de las ventas de los días `[from, to]`.
pub fn sum_days(rows: &[DailySalesRow], from: Date, to: Date) -> SalesTotals {
    let days = rows.iter().filter(|row| row.day >= from && row.day <= to);
    days.fold(SalesTotals::default(), |total, row| SalesTotals {
        invoices: total.invoices + row.invoices,
        total_usd_cents: Cents(total.total_usd_cents.0 + row.total_usd_cents),
        total_bs_cents: Cents(total.total_bs_cents.0 + row.total_bs_cents),
    })
}

/// Un punto por día, con ceros en los días sin ventas.
pub fn fill_daily_sales(dates: &[Date], rows: &[DailySalesRow]) -> Vec<DailySales> {
    let point = |date: &Date| DailySales {
        date: format_date(*date),
        totals: sum_days(rows, *date, *date),
    };
    dates.iter().map(point).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use minicajero_domain::dates::parse_local_date;

    use super::*;

    #[test]
    fn genera_los_dias_hacia_atras_incluyendo_hoy_y_cruzando_meses() {
        let dates = recent_local_dates(parse_local_date("2026-11-02").unwrap(), 4);
        let text: Vec<String> = dates.into_iter().map(format_date).collect();
        assert_eq!(text, ["2026-10-30", "2026-10-31", "2026-11-01", "2026-11-02"]);
    }

    #[test]
    fn rellena_con_ceros_los_dias_sin_ventas() {
        let day = parse_local_date("2026-10-28").unwrap();
        let rows = [DailySalesRow {
            day,
            invoices: 2,
            total_usd_cents: 500,
            total_bs_cents: 18_000,
        }];
        let filled = fill_daily_sales(&[parse_local_date("2026-10-27").unwrap(), day], &rows);
        assert_eq!(filled[0].totals, SalesTotals::default());
        assert_eq!(filled[1].totals.total_bs_cents, Cents(18_000));
    }
}
