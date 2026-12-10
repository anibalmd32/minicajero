//! Cuerpo de un abono, igual a `validatePayment` de 1.x: `amount` (> 0, hasta 2 decimales) en `currency`
//! (`USD` o `VES`), `notes` opcional y `expected_rate` opcional (la tasa que vio el operador).

use minicajero_domain::text::collapse_spaces;
use minicajero_domain::validation::{DecimalOptions, StringOptions, Validator, json_decimal};
use minicajero_domain::{Decimal, payments};
use serde_json::Value;

use crate::errors::ApiError;
use crate::models::PaymentCurrency;
use crate::services::inputs::as_object;

/// Mensaje general de los errores de un abono.
pub const PAYMENT_ERROR_MESSAGE: &str = "Revisa los datos del abono";
const AMOUNT_MAX: i64 = 1_000_000_000_000;
const NOTES_MAX_LENGTH: usize = 200;

/// Abono validado: monto en centavos o céntimos de la moneda en que se recibe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRequest {
    pub amount_cents: i64,
    pub currency: PaymentCurrency,
    pub notes: Option<String>,
    pub expected_rate: Option<Decimal>,
}

impl PaymentRequest {
    /// Moneda para las reglas del dominio.
    pub fn domain_currency(&self) -> payments::PaymentCurrency {
        match self.currency {
            PaymentCurrency::Usd => payments::PaymentCurrency::Usd,
            PaymentCurrency::Ves => payments::PaymentCurrency::Ves,
        }
    }
}

fn amount_options() -> DecimalOptions {
    DecimalOptions {
        max: Some(Decimal::from_integer(AMOUNT_MAX)),
        max_decimals: Some(2),
        ..DecimalOptions::default()
    }
}

/// Valida el abono. 400 con detalle por campo.
pub fn parse_payment(body: &Value) -> Result<PaymentRequest, ApiError> {
    let body = as_object(body)?;
    let mut v = Validator::new(body);
    let not_positive = body
        .get("amount")
        .and_then(json_decimal)
        .is_some_and(|d| d.is_negative() || d.is_zero());
    if not_positive {
        v.add_error("amount", "Debe ser mayor que 0");
    }
    let amount = v.non_negative_number("amount", &amount_options());
    let currency = v.one_of("currency", PaymentCurrency::ALL);
    let notes = v.optional_string("notes", &StringOptions::max(NOTES_MAX_LENGTH));
    let expected_rate = v.optional_non_negative_number("expected_rate", &DecimalOptions::default());
    v.finish_with(PAYMENT_ERROR_MESSAGE)?;
    Ok(PaymentRequest {
        amount_cents: amount
            .to_scaled(2)
            .and_then(|cents| i64::try_from(cents).ok())
            .unwrap_or_default(),
        currency: PaymentCurrency::parse(currency).unwrap_or(PaymentCurrency::Usd),
        notes: notes.map(|notes| collapse_spaces(&notes)),
        expected_rate,
    })
}
