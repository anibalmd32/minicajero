//! `POST /customers/:id/payments`: abono global repartido entre las facturas pendientes, de la más antigua a la
//! más reciente, con un abono por factura.

use minicajero_domain::Rate;
use minicajero_domain::payments::{PaymentAmounts, allocate_fifo, fit_to_balance};
use rocket::http::Status;
use sqlx::{PgConnection, PgPool};

use super::apply::{Target, apply_payment};
use super::guards::{convert, exceeds_balance, rate_for_payment};
use super::input::PaymentRequest;
use super::to_body;
use crate::db;
use crate::dto::cents::Cents;
use crate::dto::numbers::RateValue;
use crate::dto::payments::{AppliedPayment, CustomerPaymentResult};
use crate::errors::ApiError;
use crate::events::{EventBus, PendingEvents};
use crate::idempotency::{self, IdempotencyRequest, IdempotentResponse};
use crate::repositories::invoices;
use crate::repositories::payments::{self, PendingRow};
use crate::scope::{BusinessScope, CustomerId};
use crate::services::customers::load_customer;

fn too_large(_: minicajero_domain::MoneyError) -> ApiError {
    ApiError::BadRequest {
        message: "El monto es demasiado grande".into(),
        details: None,
    }
}

fn no_debt(name: &str) -> ApiError {
    ApiError::Conflict {
        message: format!("{name} no tiene saldo pendiente"),
        details: None,
    }
}

async fn pending_locked(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: CustomerId,
) -> Result<Vec<PendingRow>, ApiError> {
    let ids: Vec<uuid::Uuid> = payments::list_pending(conn, scope, id)
        .await?
        .iter()
        .map(|row| row.id.0)
        .collect();
    invoices::lock(conn, scope, &ids).await?;
    Ok(payments::list_pending(conn, scope, id).await?)
}

async fn distribute(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    invoices: &[PendingRow],
    (amounts, request, rate): (PaymentAmounts, &PaymentRequest, Rate),
) -> Result<Vec<AppliedPayment>, ApiError> {
    let balances: Vec<i64> = invoices.iter().map(|invoice| invoice.balance_usd_cents).collect();
    let parts = allocate_fifo(&balances, amounts, request.domain_currency(), rate).map_err(too_large)?;
    let mut applied = Vec::new();
    for part in parts {
        let Some(invoice) = invoices.get(part.index) else {
            continue;
        };
        let target = Target {
            invoice_id: invoice.id,
            balance_usd_cents: invoice.balance_usd_cents,
        };
        let payment = apply_payment(conn, pending, scope, target, part.amounts, request, rate).await?;
        let invoice_settled = part.amounts.usd_cents >= invoice.balance_usd_cents;
        applied.push(AppliedPayment {
            payment: to_body(payment)?,
            invoice_number: invoice.number,
            invoice_settled,
        });
    }
    Ok(applied)
}

async fn pay_debt(
    conn: &mut PgConnection,
    pending: &mut PendingEvents,
    scope: &BusinessScope,
    id: CustomerId,
    request: &PaymentRequest,
) -> Result<CustomerPaymentResult, ApiError> {
    let customer = load_customer(conn, scope, id).await?;
    let name = format!("{} {}", customer.first_name, customer.last_name);
    let invoices = pending_locked(conn, scope, id).await?;
    let balance: i64 = invoices.iter().map(|invoice| invoice.balance_usd_cents).sum();
    if balance <= 0 {
        return Err(no_debt(&name));
    }
    let rate = rate_for_payment(conn, scope, request).await?;
    let fitted = fit_to_balance(convert(request, rate)?, request.domain_currency(), balance);
    let amounts = fitted.ok_or_else(|| exceeds_balance(&format!("de {name}"), balance, request, rate))?;
    let payments = distribute(conn, pending, scope, &invoices, (amounts, request, rate)).await?;
    Ok(CustomerPaymentResult {
        customer: load_customer(conn, scope, id).await?,
        amount_usd_cents: Cents(amounts.usd_cents),
        amount_bs_cents: Cents(amounts.bs_cents),
        currency: request.currency,
        rate: RateValue(rate),
        payments,
    })
}

/// Registra el abono global. 404 si el cliente no es del negocio; 409 si no tiene deuda o si el abono la supera.
pub async fn record_customer_payment(
    pool: &PgPool,
    bus: &EventBus,
    scope: &BusinessScope,
    id: CustomerId,
    request: &PaymentRequest,
    key: Option<&IdempotencyRequest>,
) -> Result<IdempotentResponse, ApiError> {
    let mut tx = db::begin(pool).await?;
    if let Some(replayed) = idempotency::begin(&mut tx, scope, key).await? {
        return Ok(replayed);
    }
    let mut pending = PendingEvents::lock(&mut tx, scope).await?;
    let result = pay_debt(&mut tx, &mut pending, scope, id, request).await?;
    let response = idempotency::finish(&mut tx, scope, key, Status::Created, &result).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(response)
}
