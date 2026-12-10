//! Claves de búsqueda y orden para texto en español: minúsculas y sin diacríticos.

const COMBINING_MARKS: std::ops::RangeInclusive<char> = '\u{0300}'..='\u{036F}';

const FOLDS: [(&str, char); 21] = [
    ("àáâãäåāăą", 'a'),
    ("çćĉċč", 'c'),
    ("ď", 'd'),
    ("èéêëēĕėęě", 'e'),
    ("ĝğġģ", 'g'),
    ("ĥ", 'h'),
    ("ìíîïĩīĭį", 'i'),
    ("ĵ", 'j'),
    ("ķ", 'k'),
    ("ĺļľ", 'l'),
    ("ñńņň", 'n'),
    ("òóôõöōŏő", 'o'),
    ("ŕŗř", 'r'),
    ("śŝşš", 's'),
    ("ţť", 't'),
    ("ùúûüũūŭůűų", 'u'),
    ("ŵ", 'w'),
    ("ýÿŷ", 'y'),
    ("źżž", 'z'),
    ("ǎ", 'a'),
    ("ǐ", 'i'),
];

fn fold(letter: char) -> char {
    FOLDS
        .iter()
        .find(|(accented, _)| accented.contains(letter))
        .map_or(letter, |(_, plain)| *plain)
}

/// `"José Ñúñez"` → `"jose nunez"`. Se guarda en columnas `*_key` y se aplica igual al término buscado.
pub fn search_key(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|letter| !COMBINING_MARKS.contains(letter))
        .map(fold)
        .collect()
}

/// Une las partes no vacías con un espacio y aplica [`search_key`]: `("Jugo de  Piña", "JP-01")` → `"jugo de pina jp-01"`.
pub fn search_text(parts: &[Option<&str>]) -> String {
    let joined = parts
        .iter()
        .flatten()
        .filter(|part| !js_trim(part).is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    search_key(js_trim(&collapse_spaces(&joined)))
}

/// Reemplaza cada secuencia de espacios en blanco por un único espacio.
pub fn collapse_spaces(value: &str) -> String {
    let mut collapsed = String::with_capacity(value.len());
    let mut previous_space = false;
    for letter in value.chars() {
        let space = is_js_whitespace(letter);
        if !space {
            collapsed.push(letter);
        } else if !previous_space {
            collapsed.push(' ');
        }
        previous_space = space;
    }
    collapsed
}

/// Escapa `\`, `%` y `_` para usar el texto literal en un `LIKE … ESCAPE '\'`.
pub fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for letter in value.chars() {
        if matches!(letter, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(letter);
    }
    escaped
}

/// Longitud como la cuenta JavaScript (unidades UTF-16), para mantener los límites de 1.x.
pub fn js_length(value: &str) -> usize {
    value.encode_utf16().count()
}

/// ¿Es un espacio en blanco para JavaScript (`\s`, `trim()`)? Incluye U+FEFF y no incluye U+0085.
pub fn is_js_whitespace(letter: char) -> bool {
    letter == '\u{FEFF}' || (letter != '\u{85}' && letter.is_whitespace())
}

/// Recorta como `String.prototype.trim()` de JavaScript.
pub fn js_trim(value: &str) -> &str {
    value.trim_matches(is_js_whitespace)
}
