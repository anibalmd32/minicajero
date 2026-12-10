//! Código de vínculo: 8 símbolos de Crockford (40 bits), válido 10 minutos y de un solo uso.

use super::crockford::{normalize, symbols_from_random};
use super::secrets::{random_bytes, sha256};
use crate::errors::ApiError;

const SYMBOLS: usize = 8;

/// Código recién creado: el texto se muestra una vez y solo el hash va a la base.
pub struct GeneratedCode {
    pub plaintext: String,
    pub hash: Vec<u8>,
}

pub fn generate() -> Result<GeneratedCode, ApiError> {
    let plaintext = symbols_from_random(&random_bytes::<SYMBOLS>()?);
    let hash = sha256(plaintext.as_bytes());
    Ok(GeneratedCode { plaintext, hash })
}

/// Hash de un código escrito por una persona, o `None` si no tiene la forma de un código.
pub fn hash_input(input: &str) -> Option<Vec<u8>> {
    let normalized = normalize(input).filter(|code| code.len() == SYMBOLS)?;
    Some(sha256(normalized.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_el_codigo_con_errores_de_escritura() {
        let code = generate().unwrap();
        assert_eq!(code.plaintext.len(), 8);
        assert_eq!(hash_input(&code.plaintext.to_lowercase()), Some(code.hash.clone()));
        let spaced = format!("{} {}", &code.plaintext[..4], &code.plaintext[4..]);
        assert_eq!(hash_input(&spaced), Some(code.hash));
        assert_eq!(hash_input("ABC"), None);
    }
}
