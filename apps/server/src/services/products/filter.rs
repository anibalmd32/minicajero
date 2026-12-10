//! Criterios del listado de productos, igual a `parseProductFilter` de 1.x.

use minicajero_domain::text::{collapse_spaces, escape_like, js_length, js_trim, search_key};

use crate::errors::{ApiError, ErrorDetails};
use crate::repositories::products::ProductFilter;

const SEARCH_MAX_LENGTH: usize = 100;
const SEARCH_MAX_TERMS: usize = 6;

/// Flags del listado ya leídos de la query string.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProductFlags {
    pub active: Option<bool>,
    pub low_stock: bool,
    pub out_of_stock: bool,
}

/// `q` se divide en palabras que deben aparecer todas en nombre o código (sin mayúsculas ni tildes); el producto
/// con el código exacto va primero. `out_of_stock` tiene prioridad sobre `low_stock`.
pub fn parse_product_filter(q: Option<&str>, flags: ProductFlags, threshold: i32) -> Result<ProductFilter, ApiError> {
    let q = collapse_spaces(js_trim(q.unwrap_or_default()));
    if js_length(&q) > SEARCH_MAX_LENGTH {
        let message = format!("Debe tener como máximo {SEARCH_MAX_LENGTH} caracteres");
        return Err(ApiError::BadRequest {
            message: "Parámetros de búsqueda inválidos".into(),
            details: Some(ErrorDetails::from([("q".to_owned(), message)])),
        });
    }
    let key = search_key(&q);
    let patterns = key
        .split(' ')
        .filter(|term| !term.is_empty())
        .take(SEARCH_MAX_TERMS)
        .map(|term| format!("%{}%", escape_like(term)))
        .collect();
    let max_stock = match (flags.out_of_stock, flags.low_stock) {
        (true, _) => Some(0),
        (false, true) => Some(threshold),
        (false, false) => None,
    };
    Ok(ProductFilter {
        patterns,
        exact_code: (!q.is_empty()).then(|| q.to_uppercase()),
        active: flags.active,
        max_stock,
    })
}
