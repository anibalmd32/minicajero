//! Clientes: listado con búsqueda y saldo, alta, consulta, edición y baja, con el mismo contrato que 1.x.

mod errors;
mod filter;
mod mutations;
mod validation;

use minicajero_domain::documents::format_document;
use sqlx::PgPool;

pub use filter::{join_document_prefixes, parse_customer_filter};
pub use mutations::{create_customer, delete_customer, update_customer};
pub use validation::{CustomerData, validate_customer};

use crate::dto::cents::Cents;
use crate::dto::customers::{CustomerBody, CustomerPage};
use crate::errors::ApiError;
use crate::models::DocType;
use crate::repositories::customers::{self, CustomerRow};
use crate::scope::{BusinessScope, CustomerId};
use crate::services::pagination::Pagination;

/// `V-12345678` o `J-01234567-8`.
pub fn document_of(doc_type: DocType, doc_number: &str) -> String {
    let domain_type = minicajero_domain::documents::DocType::parse(doc_type.as_str());
    domain_type.map_or_else(
        || format!("{}-{doc_number}", doc_type.as_str()),
        |domain_type| format_document(domain_type, doc_number),
    )
}

fn to_body(row: CustomerRow) -> CustomerBody {
    let doc_type = DocType::parse(&row.doc_type).unwrap_or(DocType::V);
    CustomerBody {
        document: document_of(doc_type, &row.doc_number),
        id: row.id,
        first_name: row.first_name,
        last_name: row.last_name,
        doc_type,
        doc_number: row.doc_number,
        phone: row.phone,
        balance_usd_cents: Cents(row.balance_usd_cents),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn not_found() -> ApiError {
    ApiError::NotFound("Cliente no encontrado".into())
}

/// Página de clientes con su saldo, filtrada por búsqueda y opcionalmente solo deudores.
pub async fn search_customers(
    pool: &PgPool,
    scope: &BusinessScope,
    q: Option<&str>,
    debtors_only: bool,
    page: Pagination,
) -> Result<CustomerPage, ApiError> {
    let filter = parse_customer_filter(q, debtors_only)?;
    let mut conn = pool.acquire().await?;
    let rows = customers::list(&mut conn, scope, &filter, (page.limit, page.offset)).await?;
    Ok(CustomerPage {
        items: rows.into_iter().map(to_body).collect(),
        total: customers::count(&mut conn, scope, &filter).await?,
        limit: page.limit,
        offset: page.offset,
    })
}

/// Cliente del negocio con su saldo; 404 si no existe en este negocio.
pub async fn load_customer(
    conn: &mut sqlx::PgConnection,
    scope: &BusinessScope,
    id: CustomerId,
) -> Result<CustomerBody, ApiError> {
    customers::find(conn, scope, id)
        .await?
        .map(to_body)
        .ok_or_else(not_found)
}

/// `GET /customers/:id`.
pub async fn get_customer(pool: &PgPool, scope: &BusinessScope, id: CustomerId) -> Result<CustomerBody, ApiError> {
    load_customer(&mut *pool.acquire().await?, scope, id).await
}
