use sqlx::PgConnection;

/// Convierte la transacción recién abierta en una lectura coherente de solo lectura (`REPEATABLE READ`): todas
/// sus consultas ven la misma foto de la base.
pub async fn read_only_snapshot(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query!("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(conn)
        .await?;
    Ok(())
}
