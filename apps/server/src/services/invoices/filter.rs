//! Criterios de `GET /invoices`, iguales a `parseInvoiceFilter` de 1.x. `q` se divide en palabras y todas deben
//! coincidir: un número (`12` o `#12`) busca el número de factura o el documento del cliente, `V-123` el
//! documento por prefijo y el resto el nombre del cliente sin mayúsculas ni tildes. `from` y `to` son días locales.

use minicajero_domain::dates::{local_day_end_utc, local_day_start_utc, parse_local_date};
use minicajero_domain::text::{collapse_spaces, js_length, js_trim};
use minicajero_domain::validation::{FORBIDDEN_CHARACTER_MESSAGE, has_forbidden_character};
use uuid::Uuid;

use super::search_terms::search_terms;
use crate::errors::{ApiError, ErrorDetails};
use crate::models::{InvoiceStatus, PaymentType};
use crate::repositories::invoices::InvoiceFilter;
use crate::scope::CustomerId;

const SEARCH_MAX_LENGTH: usize = 100;
const DATE_MESSAGE: &str = "Debe ser una fecha con formato AAAA-MM-DD";

/// Criterios tal como llegan en la query string.
#[derive(Debug, Clone, Copy, Default)]
pub struct InvoiceQuery<'a> {
    pub q: Option<&'a str>,
    pub status: Option<&'a str>,
    pub payment_type: Option<&'a str>,
    pub customer_id: Option<&'a str>,
    pub from: Option<&'a str>,
    pub to: Option<&'a str>,
}

fn present(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|raw| !raw.is_empty())
}

fn option(raw: Option<&str>, field: &str, allowed: &[&str], details: &mut ErrorDetails) -> Option<String> {
    let value = present(raw)?;
    if allowed.contains(&value) {
        return Some(value.to_owned());
    }
    details.insert(
        field.to_owned(),
        format!("Valor no permitido. Opciones: {}", allowed.join(", ")),
    );
    None
}

fn date(raw: Option<&str>, field: &str, details: &mut ErrorDetails) -> Option<time::Date> {
    let value = present(raw)?;
    let parsed = parse_local_date(value);
    if parsed.is_none() {
        details.insert(field.to_owned(), DATE_MESSAGE.to_owned());
    }
    parsed
}

fn read_terms(raw: Option<&str>, details: &mut ErrorDetails) -> serde_json::Value {
    let q = collapse_spaces(js_trim(raw.unwrap_or_default()));
    if has_forbidden_character(&q) {
        details.insert("q".to_owned(), FORBIDDEN_CHARACTER_MESSAGE.to_owned());
    } else if js_length(&q) > SEARCH_MAX_LENGTH {
        details.insert(
            "q".to_owned(),
            format!("Debe tener como máximo {SEARCH_MAX_LENGTH} caracteres"),
        );
    }
    search_terms(&q)
}

fn date_range(query: &InvoiceQuery<'_>, details: &mut ErrorDetails) -> (Option<time::Date>, Option<time::Date>) {
    let (from, to) = (date(query.from, "from", details), date(query.to, "to", details));
    if from.zip(to).is_some_and(|(from, to)| from > to) {
        details.insert(
            "to".to_owned(),
            "Debe ser igual o posterior a la fecha desde".to_owned(),
        );
    }
    (from, to)
}

fn customer(raw: Option<&str>, details: &mut ErrorDetails) -> Option<CustomerId> {
    let value = present(raw)?;
    let parsed = Uuid::parse_str(value).ok().map(CustomerId);
    if parsed.is_none() {
        details.insert("customer_id".to_owned(), "Identificador inválido".to_owned());
    }
    parsed
}

/// Interpreta los criterios. 400 con detalle por campo si alguno es inválido.
pub fn parse_invoice_filter(query: &InvoiceQuery<'_>) -> Result<InvoiceFilter, ApiError> {
    let mut details = ErrorDetails::new();
    let terms = read_terms(query.q, &mut details);
    let status = option(query.status, "status", InvoiceStatus::ALL, &mut details);
    let payment_type = option(query.payment_type, "payment_type", PaymentType::ALL, &mut details);
    let customer_id = customer(query.customer_id, &mut details);
    let (from, to) = date_range(query, &mut details);
    if !details.is_empty() {
        let message = "Parámetros de búsqueda inválidos".into();
        return Err(ApiError::BadRequest {
            message,
            details: Some(details),
        });
    }
    Ok(InvoiceFilter {
        terms,
        status,
        payment_type,
        customer_id,
        from: from.map(local_day_start_utc),
        until: to.map(local_day_end_utc),
    })
}
