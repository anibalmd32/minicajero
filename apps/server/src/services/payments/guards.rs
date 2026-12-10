//! Comprobaciones de un abono: tasa vigente y la que vio el operador, conversión, saldo y factura abonable.

use std::cmp::Ordering;

use minicajero_domain::Rate;
use minicajero_domain::money::{UsdCents, format_dual, format_rate, usd_to_bs};
use minicajero_domain::payments::{PaymentAmounts, convert_payment};
use sqlx::PgConnection;

use super::input::{PAYMENT_ERROR_MESSAGE, PaymentRequest};
use crate::errors::{ApiError, ErrorDetails};
use crate::models::PaymentCurrency;
use crate::repositories::invoices::InvoiceRow;
use crate::scope::BusinessScope;
use crate::services::exchange_rates::current_rate;

const NO_RATE_MESSAGE: &str =
    "No hay tasa de cambio disponible: no se pueden registrar abonos sin tasa. Fija una tasa manual en Configuración.";
const STALE_RATE_MESSAGE: &str = "La tasa cambió desde que abriste el abono. Revisa la conversión y confirma de nuevo.";

fn conflict(message: String, details: Option<ErrorDetails>) -> ApiError {
    ApiError::Conflict { message, details }
}

fn amount_error(message: &str) -> ApiError {
    let details = ErrorDetails::from([("amount".to_owned(), message.to_owned())]);
    ApiError::BadRequest {
        message: PAYMENT_ERROR_MESSAGE.into(),
        details: Some(details),
    }
}

/// Tasa vigente: 409 si no hay o si no es la que vio el operador.
pub async fn rate_for_payment(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    request: &PaymentRequest,
) -> Result<Rate, ApiError> {
    let rate = current_rate(conn, scope)
        .await?
        .ok_or_else(|| conflict(NO_RATE_MESSAGE.into(), None))?
        .rate;
    let changed = request
        .expected_rate
        .as_ref()
        .is_some_and(|expected| expected.cmp(&rate.to_decimal()) != Ordering::Equal);
    if changed {
        let detail = format!("La tasa vigente ahora es Bs {} por $", format_rate(rate));
        return Err(conflict(
            STALE_RATE_MESSAGE.into(),
            Some(ErrorDetails::from([("rate".to_owned(), detail)])),
        ));
    }
    Ok(rate)
}

/// Convierte el abono: 400 si es demasiado grande o equivale a menos de un centavo.
pub fn convert(request: &PaymentRequest, rate: Rate) -> Result<PaymentAmounts, ApiError> {
    let amounts = convert_payment(request.amount_cents, request.domain_currency(), rate)
        .map_err(|_| amount_error("El monto es demasiado grande"))?;
    if amounts.usd_cents <= 0 || amounts.bs_cents <= 0 {
        return Err(amount_error(
            "El monto es demasiado pequeño: equivale a menos de $ 0,01",
        ));
    }
    Ok(amounts)
}

/// 409: el abono supera el saldo; muestra el disponible con la moneda del abono primero.
pub fn exceeds_balance(subject: &str, balance: i64, request: &PaymentRequest, rate: Rate) -> ApiError {
    let balance_bs = usd_to_bs(UsdCents(balance), rate).map_or(0, |bs| bs.0);
    let available = format_dual(balance, balance_bs, request.currency == PaymentCurrency::Ves);
    let message = format!("El abono supera el saldo pendiente {subject}. Saldo disponible: {available}");
    conflict(
        message,
        Some(ErrorDetails::from([(
            "amount".to_owned(),
            format!("Como máximo {available}"),
        )])),
    )
}

/// 409 si la factura está anulada, es de contado o ya está pagada.
pub fn ensure_payable(invoice: &InvoiceRow) -> Result<(), ApiError> {
    let label = format!("La factura #{}", invoice.number);
    let message = match (invoice.status.as_str(), invoice.payment_type.as_str()) {
        ("void", _) => format!("{label} está anulada: no admite abonos"),
        (_, "cash") => format!("{label} es de contado: se cobró completa al vender"),
        ("paid", _) => format!("{label} ya está pagada"),
        _ => return Ok(()),
    };
    Err(conflict(message, None))
}
