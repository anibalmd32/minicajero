use sqlx::PgConnection;

use super::CustomerRecord;
use crate::scope::{BusinessScope, CustomerId};

/// Inserta un cliente y devuelve su id.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    record: &CustomerRecord,
) -> Result<CustomerId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO customers (business_id, first_name, last_name, first_name_key, last_name_key, search_text,
                                  doc_type, doc_number, phone)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id AS "id: CustomerId""#,
        scope.business_id() as _,
        record.first_name,
        record.last_name,
        record.first_name_key,
        record.last_name_key,
        record.search_text,
        record.doc_type,
        record.doc_number,
        record.phone
    )
    .fetch_one(conn)
    .await
}

/// Reemplaza los datos del cliente si algo cambió. Devuelve `true` si hubo cambios.
pub async fn update(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: CustomerId,
    record: &CustomerRecord,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE customers
         SET first_name = $3, last_name = $4, first_name_key = $5, last_name_key = $6, search_text = $7,
             doc_type = $8, doc_number = $9, phone = $10, updated_at = now()
         WHERE business_id = $1 AND id = $2
           AND (first_name, last_name, search_text, doc_type, doc_number, phone)
               IS DISTINCT FROM ($3, $4, $7, $8, $9, $10)",
        scope.business_id() as _,
        id as _,
        record.first_name,
        record.last_name,
        record.first_name_key,
        record.last_name_key,
        record.search_text,
        record.doc_type,
        record.doc_number,
        record.phone
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Elimina un cliente. Devuelve `false` si no existía.
pub async fn delete(conn: &mut PgConnection, scope: &BusinessScope, id: CustomerId) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM customers WHERE business_id = $1 AND id = $2",
        scope.business_id() as _,
        id as _
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Facturas (de cualquier estado) del cliente.
pub async fn invoice_count(conn: &mut PgConnection, scope: &BusinessScope, id: CustomerId) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT customer_invoice_count($1, $2) AS "count!""#,
        scope.business_id() as _,
        id as _
    )
    .fetch_one(conn)
    .await
}
