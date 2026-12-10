use sqlx::PgConnection;

use crate::scope::BusinessScope;

/// Bloquea la fila de contadores del negocio hasta el fin de la transacción. Toda transacción que registra
/// eventos la toma **antes** de tocar filas de datos: así dos operaciones del mismo negocio nunca se esperan en cruz.
/// Los contadores se crean con el negocio (disparador `businesses_create_counters`).
pub async fn lock(conn: &mut PgConnection, scope: &BusinessScope) -> Result<bool, sqlx::Error> {
    let found = sqlx::query_scalar!(
        "SELECT business_id FROM business_counters WHERE business_id = $1 FOR NO KEY UPDATE",
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await?;
    Ok(found.is_some())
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
