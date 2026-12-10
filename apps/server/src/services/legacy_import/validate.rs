//! Fechas, tasas e IVA de 1.x válidos antes de importar: fechas ISO, tasas con hasta 4 decimales y > 0, IVA con
//! hasta 2 decimales. Se comprueban con el dominio, sin coma flotante.

use std::str::FromStr;

use minicajero_domain::dates::parse_instant;
use minicajero_domain::{Percent, Rate};

use super::model::LegacyData;
use super::values::invalid_file;
use crate::errors::ApiError;

const MAX_RATE_SCALED: i64 = 1_000_000_000 * 10_000;
const MAX_PERCENT_SCALED: i64 = 100 * 100;

fn date(value: &str) -> Result<(), ApiError> {
    parse_instant(value)
        .map(|_| ())
        .ok_or_else(|| invalid_file(&format!("tiene una fecha inválida ({value})")))
}

fn rate(value: &str) -> Result<(), ApiError> {
    let valid = Rate::from_str(value).is_ok_and(|rate| (1..=MAX_RATE_SCALED).contains(&rate.scaled()));
    valid
        .then_some(())
        .ok_or_else(|| invalid_file(&format!("tiene una tasa inválida ({value})")))
}

fn percent(value: &str) -> Result<(), ApiError> {
    let valid = Percent::from_str(value).is_ok_and(|percent| (0..=MAX_PERCENT_SCALED).contains(&percent.scaled()));
    valid
        .then_some(())
        .ok_or_else(|| invalid_file(&format!("tiene un IVA inválido ({value})")))
}

/// 400 con el primer valor inválido.
pub fn validate(data: &LegacyData) -> Result<(), ApiError> {
    percent(&data.settings.tax_percent)?;
    for customer in &data.customers {
        date(&customer.created_at)?;
        date(&customer.updated_at)?;
    }
    for product in &data.products {
        date(&product.created_at)?;
        date(&product.updated_at)?;
    }
    for invoice in &data.invoices {
        rate(&invoice.rate)?;
        percent(&invoice.tax_percent)?;
        date(&invoice.created_at)?;
        invoice.voided_at.as_deref().map(date).transpose()?;
    }
    for payment in &data.payments {
        rate(&payment.rate)?;
        date(&payment.created_at)?;
    }
    data.movements
        .iter()
        .try_for_each(|movement| date(&movement.created_at))
}
