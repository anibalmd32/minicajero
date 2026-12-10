use sqlx::PgConnection;

/// Convierte la transacción recién abierta en una lectura coherente de solo lectura (`REPEATABLE READ`): todas
/// sus consultas ven la misma foto de la base.
pub async fn read_only_snapshot(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query!("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(conn)
        .await?;
    Ok(())
}

/// Amplía el tiempo máximo de las sentencias de esta transacción: una exportación en flujo espera al cliente.
/// A cambio, la sesión se corta si queda 60 s abierta sin ejecutar nada: una foto abierta frena la limpieza de
/// toda la base y retiene una conexión del pool.
pub async fn allow_long_statements(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query!("SET LOCAL statement_timeout = '300s'")
        .execute(&mut *conn)
        .await?;
    sqlx::query!("SET LOCAL idle_in_transaction_session_timeout = '60s'")
        .execute(conn)
        .await?;
    Ok(())
}
