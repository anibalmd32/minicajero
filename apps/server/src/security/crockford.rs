//! Base32 de Crockford: sin I, L, O ni U para que un código dictado o copiado a mano no se confunda.

/// Alfabeto de 32 símbolos.
pub const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

const SYMBOL_MASK: u8 = 0b1_1111;

/// Convierte bytes aleatorios en símbolos: cada byte aporta sus 5 bits bajos (256 es múltiplo de 32, sin sesgo).
pub fn symbols_from_random(random: &[u8]) -> String {
    random
        .iter()
        .map(|byte| char::from(ALPHABET[usize::from(byte & SYMBOL_MASK)]))
        .collect()
}

/// Forma canónica de lo que escribe una persona: mayúsculas, sin espacios ni guiones, `O→0` e `I/L→1`.
/// `None` si queda algún carácter fuera del alfabeto.
pub fn normalize(input: &str) -> Option<String> {
    input
        .chars()
        .filter(|letter| !letter.is_whitespace() && *letter != '-')
        .map(|letter| match letter.to_ascii_uppercase() {
            'O' => Some('0'),
            'I' | 'L' => Some('1'),
            other if other.is_ascii() && ALPHABET.contains(&(other as u8)) => Some(other),
            _ => None,
        })
        .collect()
}

/// Agrupa en bloques de `size` separados por guiones: `ABCDEFGHJK` → `ABCDE-FGHJK`.
pub fn group(symbols: &str, size: usize) -> String {
    symbols
        .as_bytes()
        .chunks(size.max(1))
        .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_lo_que_escribe_una_persona() {
        assert_eq!(normalize(" mc-abo1l-xyz ").as_deref(), Some("MCAB011XYZ"));
        assert_eq!(normalize("ÁB"), None);
        assert_eq!(normalize("AU"), None);
    }

    #[test]
    fn convierte_bytes_en_simbolos_del_alfabeto() {
        assert_eq!(symbols_from_random(&[0, 31, 32, 255]), "0Z0Z");
        assert_eq!(group("ABCDEFGHJKMN", 5), "ABCDE-FGHJK-MN");
    }
}
