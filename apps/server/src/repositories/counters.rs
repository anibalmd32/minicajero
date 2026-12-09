use sqlx::PgConnection;

use crate::scope::BusinessScope;

/// Crea los contadores del negocio en cero.
pub async fn insert(conn: &mut PgConnection, scope: &BusinessScope) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO business_counters (business_id) VALUES ($1)",
        scope.business_id() as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Siguiente número de factura. El `UPDATE` bloquea la fila del contador hasta el fin de la transacción,
/// así que dos ventas del mismo negocio nunca reciben el mismo número.
pub async fn next_invoice_number(conn: &mut PgConnection, scope: &BusinessScope) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        "UPDATE business_counters SET invoice_number = invoice_number + 1
         WHERE business_id = $1 RETURNING invoice_number",
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Siguiente `seq` del libro de eventos, con el mismo bloqueo de fila.
pub async fn next_event_seq(conn: &mut PgConnection, scope: &BusinessScope) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        "UPDATE business_counters SET event_seq = event_seq + 1
         WHERE business_id = $1 RETURNING event_seq",
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}
