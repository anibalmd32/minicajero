//! Filas de la exportación del negocio como objetos JSON, en flujo y sin columnas internas (claves de búsqueda,
//! `business_id`, hashes ni correos).

use rocket::futures::stream::BoxStream;
use serde_json::Value;
use sqlx::PgConnection;

use crate::scope::BusinessScope;

/// Flujo de filas JSON.
pub type Rows<'c> = BoxStream<'c, Result<Value, sqlx::Error>>;

/// Configuración del negocio.
pub async fn business(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Value, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT jsonb_build_object('id', id, 'name', name, 'rif', rif, 'address', address, 'phone', phone,
                  'tax_percent', tax_percent, 'display_currency', display_currency, 'rate_mode', rate_mode,
                  'low_stock_threshold', low_stock_threshold, 'timezone', timezone, 'created_at', created_at) AS "row!"
           FROM businesses WHERE id = $1"#,
        scope.business_id() as _
    )
    .fetch_one(conn)
    .await
}

/// Clientes, del más antiguo al más reciente.
pub fn customers<'c>(conn: &'c mut PgConnection, scope: &BusinessScope) -> Rows<'c> {
    sqlx::query_scalar!(
        r#"SELECT jsonb_build_object('id', id, 'first_name', first_name, 'last_name', last_name, 'doc_type', doc_type,
                  'doc_number', doc_number, 'phone', phone, 'created_at', created_at, 'updated_at', updated_at) AS "row!"
           FROM customers WHERE business_id = $1 ORDER BY created_at, id"#,
        scope.business_id() as _
    )
    .fetch(conn)
}

/// Productos, del más antiguo al más reciente.
pub fn products<'c>(conn: &'c mut PgConnection, scope: &BusinessScope) -> Rows<'c> {
    sqlx::query_scalar!(
        r#"SELECT jsonb_build_object('id', id, 'code', code, 'name', name, 'price_usd_cents', price_usd_cents,
                  'stock', stock, 'active', active, 'created_at', created_at, 'updated_at', updated_at) AS "row!"
           FROM products WHERE business_id = $1 ORDER BY created_at, id"#,
        scope.business_id() as _
    )
    .fetch(conn)
}

/// Facturas por número, cada una con sus líneas.
pub fn invoices<'c>(conn: &'c mut PgConnection, scope: &BusinessScope) -> Rows<'c> {
    sqlx::query_scalar!(
        r#"SELECT to_jsonb(i) - 'business_id' || jsonb_build_object('items', COALESCE((
                    SELECT jsonb_agg(to_jsonb(it) - 'business_id' - 'invoice_id' ORDER BY it.line_number)
                    FROM invoice_items it WHERE it.business_id = i.business_id AND it.invoice_id = i.id), '[]'::JSONB))
                  AS "row!"
           FROM invoices i WHERE i.business_id = $1 ORDER BY i.number"#,
        scope.business_id() as _
    )
    .fetch(conn)
}

/// Abonos, del más antiguo al más reciente.
pub fn payments<'c>(conn: &'c mut PgConnection, scope: &BusinessScope) -> Rows<'c> {
    sqlx::query_scalar!(
        r#"SELECT to_jsonb(p) - 'business_id' AS "row!" FROM payments p WHERE p.business_id = $1 ORDER BY p.created_at, p.id"#,
        scope.business_id() as _
    )
    .fetch(conn)
}

/// Movimientos de stock, del más antiguo al más reciente.
pub fn stock_movements<'c>(conn: &'c mut PgConnection, scope: &BusinessScope) -> Rows<'c> {
    sqlx::query_scalar!(
        r#"SELECT to_jsonb(m) - 'business_id' AS "row!" FROM stock_movements m WHERE m.business_id = $1
           ORDER BY m.created_at, m.id"#,
        scope.business_id() as _
    )
    .fetch(conn)
}
