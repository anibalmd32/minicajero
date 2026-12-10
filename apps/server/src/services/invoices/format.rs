//! Textos de los mensajes de ventas y abonos, iguales a los de 1.x.

use minicajero_domain::money::format_count;

use crate::scope::ProductId;

/// `1 unidad` o `1.000 unidades`.
pub fn units(count: i64) -> String {
    match count {
        1 => "1 unidad".to_owned(),
        count => format!("{} unidades", format_count(count)),
    }
}

/// Campo del detalle de un producto: `products.<id>`.
pub fn product_key(id: impl std::fmt::Display) -> String {
    format!("products.{id}")
}

/// Campo del detalle de un precio que cambió: `prices.<id>`.
pub fn price_key(id: ProductId) -> String {
    format!("prices.{id}")
}
