use crate::db::Tx;

pub async fn find_value(tx: &mut Tx, key: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!("SELECT value FROM app_meta WHERE key = $1", key)
        .fetch_optional(&mut **tx)
        .await
}

pub async fn save_value(tx: &mut Tx, key: &str, value: &str) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO app_meta (key, value) VALUES ($1, $2)
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = now()",
        key,
        value
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
