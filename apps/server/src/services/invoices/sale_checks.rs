//! Comprobaciones de una venta dentro de su transacción, en el orden de 1.x: cliente, tasa, productos activos,
//! stock disponible y valores que vio el operador (precios, tasa e IVA).

use minicajero_domain::money::{format_percent, format_rate, format_usd};
use minicajero_domain::{Decimal, Percent, Rate};
use sqlx::PgConnection;
use std::cmp::Ordering;

use super::format::{price_key, product_key, units};
use super::sale_input::{SALE_ERROR_MESSAGE, SaleRequest};
use super::sale_lines::SaleLine;
use super::sale_products::SaleProducts;
use crate::errors::{ApiError, ErrorDetails};
use crate::repositories::customers;
use crate::scope::{BusinessScope, CustomerId};

const STALE_SALE_MESSAGE: &str =
    "Los precios, la tasa o el IVA cambiaron desde que revisaste la venta. Revisa el nuevo total y confirma de nuevo.";
const NO_RATE_FOR_SALE_MESSAGE: &str = "No hay tasa de cambio disponible: no se puede vender sin tasa. Fija una tasa manual en Configuración para continuar.";

fn conflict(message: impl Into<String>, details: ErrorDetails) -> ApiError {
    ApiError::Conflict {
        message: message.into(),
        details: Some(details),
    }
}

/// 400 si el cliente indicado no es del negocio.
pub async fn ensure_customer(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: Option<CustomerId>,
) -> Result<(), ApiError> {
    let Some(id) = id else { return Ok(()) };
    if customers::find(conn, scope, id).await?.is_some() {
        return Ok(());
    }
    Err(ApiError::BadRequest {
        message: SALE_ERROR_MESSAGE.into(),
        details: Some(ErrorDetails::from([(
            "customer_id".to_owned(),
            "El cliente no existe".to_owned(),
        )])),
    })
}

/// 409 «no se puede vender sin tasa».
pub fn no_rate_for_sale() -> ApiError {
    ApiError::Conflict {
        message: NO_RATE_FOR_SALE_MESSAGE.into(),
        details: None,
    }
}

/// 409 con el disponible por producto si alguna línea pide más de lo que hay.
pub fn ensure_stock(lines: &[SaleLine], products: &SaleProducts) -> Result<(), ApiError> {
    let mut details = ErrorDetails::new();
    let mut names = Vec::new();
    for line in lines {
        let Some(product) = products.get(&line.product_id) else {
            continue;
        };
        if i64::from(product.stock) >= line.quantity {
            continue;
        }
        let available = i64::from(product.stock);
        let message = format!(
            "{}: disponible {}, solicitado {}",
            product.name,
            units(available),
            units(line.quantity)
        );
        details.insert(product_key(product.id), message);
        names.push(format!("{} (disponible {})", product.name, product.stock));
    }
    match names.is_empty() {
        true => Ok(()),
        false => Err(conflict(format!("Stock insuficiente: {}", names.join(", ")), details)),
    }
}

fn differs(expected: Option<&Decimal>, current: &Decimal) -> bool {
    expected.is_some_and(|expected| expected.cmp(current) != Ordering::Equal)
}

fn changed_prices(lines: &[SaleLine], products: &SaleProducts, details: &mut ErrorDetails) {
    for line in lines {
        let Some(product) = products.get(&line.product_id) else {
            continue;
        };
        let Some(expected) = line
            .expected_price_usd_cents
            .filter(|price| *price != product.price_usd_cents)
        else {
            continue;
        };
        let (before, now) = (format_usd(expected), format_usd(product.price_usd_cents));
        let message = format!("{}: el precio cambió de {before} a {now}", product.name);
        details.insert(price_key(product.id), message);
    }
}

/// 409 si los precios, la tasa o el IVA que vio el operador ya no son los vigentes.
pub fn ensure_unchanged(sale: &SaleRequest, products: &SaleProducts, rate: Rate, tax: Percent) -> Result<(), ApiError> {
    let mut details = ErrorDetails::new();
    changed_prices(&sale.lines, products, &mut details);
    if differs(sale.expected_rate.as_ref(), &rate.to_decimal()) {
        let message = format!("La tasa vigente ahora es Bs {} por $", format_rate(rate));
        details.insert("rate".to_owned(), message);
    }
    if differs(sale.expected_tax_percent.as_ref(), &tax.to_decimal()) {
        let message = format!("El IVA configurado ahora es {} %", format_percent(tax));
        details.insert("tax_percent".to_owned(), message);
    }
    match details.is_empty() {
        true => Ok(()),
        false => Err(conflict(STALE_SALE_MESSAGE, details)),
    }
}
