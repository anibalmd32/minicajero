//! Ventas: registro con snapshot, número y descuento de stock; listado con búsqueda y totales; detalle.

mod create;
mod fields;
mod filter;
mod format;
mod sale_checks;
mod sale_input;
mod sale_lines;
mod sale_products;
mod search;
mod search_terms;
mod void;

use sqlx::{PgConnection, PgPool};

pub use create::create_invoice;
pub use fields::{to_fields, to_summary};
pub use filter::{InvoiceQuery, parse_invoice_filter};
pub use format::units;
pub use sale_input::{SALE_ERROR_MESSAGE, SaleRequest, parse_sale};
pub use sale_lines::{MAX_LINE_QUANTITY, MAX_SALE_LINES, SaleLine, group_sale_lines};
pub use search::{recent_invoices, search_invoices};
pub use void::{parse_void_reason, void_invoice};

use crate::dto::cents::Cents;
use crate::dto::invoices::{InvoiceChangedPayload, InvoiceDetailBody, InvoiceItemBody};
use crate::errors::ApiError;
use crate::repositories::invoices::{self, InvoiceRow, ItemRow};
use crate::scope::{BusinessScope, InvoiceId};
use crate::services::customers::load_customer;

/// 404 de una factura que no es del negocio.
pub fn not_found() -> ApiError {
    ApiError::NotFound("Factura no encontrada".into())
}

/// Factura del negocio; 404 si no existe en este negocio.
pub async fn find_invoice(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
) -> Result<InvoiceRow, ApiError> {
    invoices::find(conn, scope, id).await?.ok_or_else(not_found)
}

fn item_body(row: ItemRow) -> InvoiceItemBody {
    InvoiceItemBody {
        id: row.id,
        invoice_id: row.invoice_id,
        product_id: row.product_id,
        product_code: row.product_code,
        product_name: row.product_name,
        quantity: row.quantity,
        unit_price_usd_cents: Cents(row.unit_price_usd_cents),
        unit_price_bs_cents: Cents(row.unit_price_bs_cents),
        line_total_usd_cents: Cents(row.line_total_usd_cents),
        line_total_bs_cents: Cents(row.line_total_bs_cents),
    }
}

/// Factura con sus líneas y el cliente completo (con su saldo).
pub async fn load_invoice(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
) -> Result<InvoiceDetailBody, ApiError> {
    let row = find_invoice(conn, scope, id).await?;
    let customer = match row.customer_id {
        Some(customer_id) => Some(load_customer(conn, scope, customer_id).await?),
        None => None,
    };
    let items = invoices::list_items(conn, scope, id).await?;
    Ok(InvoiceDetailBody {
        invoice: to_fields(row)?,
        customer,
        items: items.into_iter().map(item_body).collect(),
        payments: crate::services::payments::invoice_payments(conn, scope, id).await?,
    })
}

/// `GET /invoices/:id`.
pub async fn get_invoice(pool: &PgPool, scope: &BusinessScope, id: InvoiceId) -> Result<InvoiceDetailBody, ApiError> {
    load_invoice(&mut *pool.acquire().await?, scope, id).await
}

/// Contenido de `invoice.created` e `invoice.voided`, leído en la transacción del cambio.
pub async fn changed_payload(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: InvoiceId,
) -> Result<InvoiceChangedPayload, ApiError> {
    let fields = to_fields(find_invoice(conn, scope, id).await?)?;
    let customer_balance = match fields.customer_id {
        Some(customer_id) => Some(load_customer(conn, scope, customer_id).await?.balance_usd_cents),
        None => None,
    };
    Ok(InvoiceChangedPayload {
        id: fields.id,
        number: fields.number,
        status: fields.status,
        payment_type: fields.payment_type,
        customer_id: fields.customer_id,
        total_usd_cents: fields.total_usd_cents,
        total_bs_cents: fields.total_bs_cents,
        balance_usd_cents: fields.balance_usd_cents,
        customer_balance_usd_cents: customer_balance,
    })
}
