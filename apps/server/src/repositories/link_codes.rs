use sqlx::PgConnection;

/// Borra, en todos los negocios, los códigos de vínculo vencidos o usados hace más de un día (tarea periódica).
pub async fn delete_stale(conn: &mut PgConnection) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM link_codes
         WHERE (used_at IS NULL AND expires_at <= now()) OR used_at <= now() - interval '1 day'"
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}
