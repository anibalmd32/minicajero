//! Clientes del negocio. El saldo y las facturas salen de funciones SQL (`customer_balance_usd_cents`,
//! `customer_invoice_count`) que las tareas de ventas y abonos completan.

mod search;
mod writes;

use sqlx::PgConnection;
use time::OffsetDateTime;

pub use search::{SearchFilter, count, list};
pub use writes::{delete, insert, invoice_count, update};

use crate::scope::{BusinessScope, CustomerId};

/// Datos guardados de un cliente, con sus claves de búsqueda y orden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerRecord {
    pub first_name: String,
    pub last_name: String,
    pub first_name_key: String,
    pub last_name_key: String,
    pub search_text: String,
    pub doc_type: String,
    pub doc_number: String,
    pub phone: Option<String>,
}

/// Cliente leído con su saldo en centavos de USD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerRow {
    pub id: CustomerId,
    pub first_name: String,
    pub last_name: String,
    pub doc_type: String,
    pub doc_number: String,
    pub phone: Option<String>,
    pub balance_usd_cents: i64,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Cliente por id, con su saldo.
pub async fn find(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: CustomerId,
) -> Result<Option<CustomerRow>, sqlx::Error> {
    sqlx::query_as!(
        CustomerRow,
        r#"SELECT id AS "id: CustomerId", first_name, last_name, doc_type, doc_number, phone,
                  customer_balance_usd_cents(business_id, id) AS "balance_usd_cents!", created_at, updated_at
           FROM customers WHERE business_id = $1 AND id = $2"#,
        scope.business_id() as _,
        id as _
    )
    .fetch_optional(conn)
    .await
}

/// Id del cliente con ese documento en el negocio.
pub async fn find_id_by_document(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    doc_type: &str,
    doc_number: &str,
) -> Result<Option<CustomerId>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT id AS "id: CustomerId" FROM customers WHERE business_id = $1 AND doc_type = $2 AND doc_number = $3"#,
        scope.business_id() as _,
        doc_type,
        doc_number
    )
    .fetch_optional(conn)
    .await
}
