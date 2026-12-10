//! Código de producto: cubre EAN-13/8, UPC, ITF, Code 39 y Code 128, además de códigos internos (`HAR-001`).

/// Longitud máxima del código de un producto.
pub const PRODUCT_CODE_MAX_LENGTH: usize = 64;

fn is_visible_ascii(letter: char) -> bool {
    ('\u{21}'..='\u{7e}').contains(&letter)
}

fn is_printable_ascii(letter: char) -> bool {
    letter == ' ' || is_visible_ascii(letter)
}

/// Forma en que se guarda y se compara un código: recortado y en mayúsculas. `None` si no es válido.
pub fn normalize_product_code(raw: &str) -> Option<String> {
    let code = crate::text::js_trim(raw);
    let first_and_last_visible =
        code.chars().next().is_some_and(is_visible_ascii) && code.chars().next_back().is_some_and(is_visible_ascii);
    let valid = first_and_last_visible && code.len() <= PRODUCT_CODE_MAX_LENGTH && code.chars().all(is_printable_ascii);
    valid.then(|| code.to_ascii_uppercase())
}
