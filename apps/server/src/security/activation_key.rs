//! Clave de activación `MC-XXXXX-XXXXX-XXXXX-XXXXX`: 20 símbolos de Crockford (100 bits) con prefijo fijo.

use super::crockford::{group, normalize, symbols_from_random};
use super::secrets::{random_bytes, sha256};
use crate::errors::ApiError;

const PREFIX: &str = "MC";
const SYMBOLS: usize = 20;
const GROUP_SIZE: usize = 5;

/// Clave recién creada: el texto se muestra una vez y solo el hash va a la base.
pub struct GeneratedKey {
    pub plaintext: String,
    pub hash: Vec<u8>,
}

/// Genera una clave con el generador del sistema.
pub fn generate() -> Result<GeneratedKey, ApiError> {
    let symbols = symbols_from_random(&random_bytes::<SYMBOLS>()?);
    Ok(GeneratedKey {
        plaintext: format!("{PREFIX}-{}", group(&symbols, GROUP_SIZE)),
        hash: sha256(format!("{PREFIX}{symbols}").as_bytes()),
    })
}

/// Hash de una clave escrita por una persona, o `None` si no tiene la forma de una clave.
/// Acepta minúsculas, espacios, guiones y la confusión de `O/0` e `I/L/1`; el prefijo `MC` es opcional.
pub fn hash_input(input: &str) -> Option<Vec<u8>> {
    let normalized = normalize(input)?;
    let symbols = match normalized.len() {
        length if length == SYMBOLS + PREFIX.len() => normalized.strip_prefix(PREFIX)?.to_owned(),
        SYMBOLS => normalized,
        _ => return None,
    };
    Some(sha256(format!("{PREFIX}{symbols}").as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_clave_generada_tiene_el_formato_y_su_hash() {
        let key = generate().unwrap();
        assert_eq!(key.plaintext.len(), "MC-XXXXX-XXXXX-XXXXX-XXXXX".len());
        assert!(key.plaintext.starts_with("MC-"));
        assert_eq!(hash_input(&key.plaintext), Some(key.hash.clone()));
        let typed = key.plaintext.to_lowercase().replace('-', " ");
        assert_eq!(hash_input(&typed), Some(key.hash.clone()));
        assert_eq!(hash_input(&key.plaintext[3..]), Some(key.hash));
    }

    #[test]
    fn rechaza_textos_que_no_son_claves() {
        assert_eq!(hash_input("MC-123"), None);
        assert_eq!(hash_input("XX-ABCDE-ABCDE-ABCDE-ABCDE"), None);
        assert_eq!(hash_input("MC-ABCDE-ABCDE-ABCDE-ABCDU"), None);
    }

    #[test]
    fn confunde_o_con_cero_e_i_con_uno() {
        assert_eq!(
            hash_input("MC-OOOOO-IIIII-LLLLL-00000"),
            hash_input("MC-00000-11111-11111-00000")
        );
    }
}
