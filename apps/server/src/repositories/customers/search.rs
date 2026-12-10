//! Búsqueda de clientes con una consulta fija: cada término llega como una fila de varios arreglos paralelos y
//! la función SQL `customer_matches_terms` exige que coincidan todos. `doc_type` no vacío marca un término por
//! documento; si no, es de texto.

use sqlx::PgConnection;

use super::CustomerRow;
use crate::scope::{BusinessScope, CustomerId};

/// Términos ya convertidos en patrones `LIKE` (escapados); `""` marca una alternativa ausente.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchFilter {
    pub doc_types: Vec<String>,
    pub doc_prefixes: Vec<String>,
    pub text_patterns: Vec<String>,
    pub doc_digits: Vec<String>,
    pub phone_digits: Vec<String>,
    pub debtors_only: bool,
}

/// Página de clientes que cumplen el filtro, ordenados por nombre y apellidos.
pub async fn list(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    filter: &SearchFilter,
    page: (i64, i64),
) -> Result<Vec<CustomerRow>, sqlx::Error> {
    sqlx::query_as!(
        CustomerRow,
        r#"SELECT c.id AS "id: CustomerId", c.first_name, c.last_name, c.doc_type, c.doc_number, c.phone,
                  customer_balance_usd_cents(c.business_id, c.id) AS "balance_usd_cents!", c.created_at, c.updated_at
           FROM customers c
           WHERE c.business_id = $1 AND (NOT $2::BOOLEAN OR customer_balance_usd_cents(c.business_id, c.id) > 0)
             AND customer_matches_terms(c.doc_type, c.doc_number, c.search_text, c.phone, $3, $4, $5, $6, $7)
           ORDER BY c.first_name_key COLLATE "C", c.last_name_key COLLATE "C", c.id LIMIT $8 OFFSET $9"#,
        scope.business_id() as _,
        filter.debtors_only,
        &filter.doc_types,
        &filter.doc_prefixes,
        &filter.text_patterns,
        &filter.doc_digits,
        &filter.phone_digits,
        page.0,
        page.1
    )
    .fetch_all(conn)
    .await
}

/// Total de clientes que cumplen el filtro.
pub async fn count(conn: &mut PgConnection, scope: &BusinessScope, filter: &SearchFilter) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM customers c
           WHERE c.business_id = $1 AND (NOT $2::BOOLEAN OR customer_balance_usd_cents(c.business_id, c.id) > 0)
             AND customer_matches_terms(c.doc_type, c.doc_number, c.search_text, c.phone, $3, $4, $5, $6, $7)"#,
        scope.business_id() as _,
        filter.debtors_only,
        &filter.doc_types,
        &filter.doc_prefixes,
        &filter.text_patterns,
        &filter.doc_digits,
        &filter.phone_digits
    )
    .fetch_one(conn)
    .await
}
