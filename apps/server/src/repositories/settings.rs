use sqlx::PgConnection;

use crate::scope::BusinessScope;

/// Configuración guardada en las columnas de `businesses`. Los textos opcionales vacíos se guardan como `NULL`.
/// El IVA va como entero escalado por 100 (16,25 % → 1625).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsRow {
    pub name: String,
    pub rif: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub tax_percent_scaled: i64,
    pub display_currency: String,
    pub low_stock_threshold: i32,
}

/// Configuración del negocio.
pub async fn find(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Option<SettingsRow>, sqlx::Error> {
    sqlx::query_as!(
        SettingsRow,
        r#"SELECT name, rif, address, phone, (tax_percent * 100)::BIGINT AS "tax_percent_scaled!",
                  display_currency, low_stock_threshold
           FROM businesses WHERE id = $1"#,
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await
}

/// Umbral de stock bajo del negocio.
pub async fn low_stock_threshold(conn: &mut PgConnection, scope: &BusinessScope) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT low_stock_threshold FROM businesses WHERE id = $1",
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Guarda la configuración completa.
pub async fn update(conn: &mut PgConnection, scope: &BusinessScope, row: &SettingsRow) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE businesses
         SET name = $2, rif = $3, address = $4, phone = $5, tax_percent = $6::BIGINT / 100.0,
             display_currency = $7, low_stock_threshold = $8, updated_at = now()
         WHERE id = $1",
        scope.business_id() as _,
        row.name,
        row.rif,
        row.address,
        row.phone,
        row.tax_percent_scaled,
        row.display_currency,
        row.low_stock_threshold
    )
    .execute(conn)
    .await?;
    Ok(())
}
