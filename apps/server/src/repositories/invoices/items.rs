use sqlx::PgConnection;
use uuid::Uuid;

use crate::scope::{BusinessScope, InvoiceId, ProductId};

/// Líneas de una factura nueva en arreglos paralelos, en el orden en que se muestran.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewItems {
    pub product_ids: Vec<Uuid>,
    pub product_names: Vec<String>,
    pub quantities: Vec<i32>,
    pub unit_price_usd_cents: Vec<i64>,
    pub unit_price_bs_cents: Vec<i64>,
    pub line_total_usd_cents: Vec<i64>,
    pub line_total_bs_cents: Vec<i64>,
}

/// Línea guardada con el código actual del producto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRow {
    pub id: Uuid,
    pub invoice_id: InvoiceId,
    pub product_id: ProductId,
    pub product_code: Option<String>,
    pub product_name: String,
    pub quantity: i32,
    pub unit_price_usd_cents: i64,
    pub unit_price_bs_cents: i64,
    pub line_total_usd_cents: i64,
    pub line_total_bs_cents: i64,
}

/// Inserta todas las líneas en una sentencia, numeradas desde 1.
pub async fn insert_items(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    invoice_id: InvoiceId,
    items: &NewItems,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO invoice_items (business_id, invoice_id, line_number, product_id, product_name, quantity,
                                    unit_price_usd_cents, unit_price_bs_cents, line_total_usd_cents, line_total_bs_cents)
         SELECT $1, $2, t.line_number::INTEGER, t.product_id, t.product_name, t.quantity, t.unit_usd, t.unit_bs,
                t.line_usd, t.line_bs
         FROM unnest($3::UUID[], $4::TEXT[], $5::INTEGER[], $6::BIGINT[], $7::BIGINT[], $8::BIGINT[], $9::BIGINT[])
              WITH ORDINALITY AS t(product_id, product_name, quantity, unit_usd, unit_bs, line_usd, line_bs, line_number)",
        scope.business_id() as _,
        invoice_id as _,
        &items.product_ids,
        &items.product_names,
        &items.quantities,
        &items.unit_price_usd_cents,
        &items.unit_price_bs_cents,
        &items.line_total_usd_cents,
        &items.line_total_bs_cents
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Líneas de una factura en su orden.
pub async fn list_items(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    invoice_id: InvoiceId,
) -> Result<Vec<ItemRow>, sqlx::Error> {
    sqlx::query_as!(
        ItemRow,
        r#"SELECT it.id, it.invoice_id AS "invoice_id: InvoiceId", it.product_id AS "product_id: ProductId",
                  p.code AS "product_code?", it.product_name, it.quantity, it.unit_price_usd_cents,
                  it.unit_price_bs_cents, it.line_total_usd_cents, it.line_total_bs_cents
           FROM invoice_items it
           LEFT JOIN products p ON p.business_id = it.business_id AND p.id = it.product_id
           WHERE it.business_id = $1 AND it.invoice_id = $2
           ORDER BY it.line_number"#,
        scope.business_id() as _,
        invoice_id as _
    )
    .fetch_all(conn)
    .await
}
