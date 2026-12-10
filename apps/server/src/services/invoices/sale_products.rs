//! Productos de una venta: deben ser del negocio (400) y estar activos (409).

use std::collections::HashMap;

use sqlx::PgConnection;

use super::format::product_key;
use super::sale_lines::SaleLine;
use crate::errors::{ApiError, ErrorDetails};
use crate::repositories::products::{self, ProductRow};
use crate::scope::{BusinessScope, ProductId};

/// Productos de la venta por id.
pub type SaleProducts = HashMap<ProductId, ProductRow>;

fn problems(lines: &[SaleLine], found: &SaleProducts) -> (ErrorDetails, ErrorDetails) {
    let (mut missing, mut inactive) = (ErrorDetails::new(), ErrorDetails::new());
    for line in lines {
        let id = line.product_id;
        match found.get(&id) {
            None => missing.insert(product_key(id), format!("El producto {id} no existe")),
            Some(product) if !product.active => {
                inactive.insert(product_key(id), format!("{} está desactivado", product.name))
            }
            Some(_) => None,
        };
    }
    (missing, inactive)
}

/// Productos de las líneas: 400 si alguno no es del negocio y 409 si alguno está desactivado.
pub async fn load_products(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    lines: &[SaleLine],
) -> Result<SaleProducts, ApiError> {
    let ids: Vec<uuid::Uuid> = lines.iter().map(|line| line.product_id.0).collect();
    let found = products::find_many(conn, scope, &ids).await?;
    let found: SaleProducts = found.into_iter().map(|product| (product.id, product)).collect();
    let (missing, inactive) = problems(lines, &found);
    if !missing.is_empty() {
        let message = "Hay productos que no existen".into();
        return Err(ApiError::BadRequest {
            message,
            details: Some(missing),
        });
    }
    if !inactive.is_empty() {
        let message = "Hay productos desactivados: actívalos o quítalos de la venta".into();
        return Err(ApiError::Conflict {
            message,
            details: Some(inactive),
        });
    }
    Ok(found)
}
