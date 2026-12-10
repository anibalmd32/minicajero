//! Valores aleatorios del sistema, hashes SHA-256 y comparación en tiempo constante.

use rand::TryRng;
use rand::rngs::SysRng;
use sha2::{Digest, Sha256};

use crate::errors::ApiError;

/// Bytes del generador del sistema operativo.
pub fn random_bytes<const N: usize>() -> Result<[u8; N], ApiError> {
    let mut bytes = [0_u8; N];
    SysRng
        .try_fill_bytes(&mut bytes)
        .map_err(|error| ApiError::Internal(format!("generador aleatorio: {error}")))?;
    Ok(bytes)
}

/// SHA-256 de un texto: lo único que se guarda de claves, códigos y tokens.
pub fn sha256(value: &[u8]) -> Vec<u8> {
    Sha256::digest(value).to_vec()
}

/// Compara dos secuencias sin cortar en la primera diferencia.
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let length_differs = u8::from(left.len() != right.len());
    let difference = left
        .iter()
        .zip(right.iter())
        .fold(length_differs, |acc, (a, b)| acc | (a ^ b));
    difference == 0
}

const BASE64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64url sin relleno (RFC 4648 §5).
pub fn base64url(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let block = chunk.iter().fold(0_u32, |acc, byte| (acc << 8) | u32::from(*byte)) << (8 * (3 - chunk.len()));
        for index in 0..=chunk.len() {
            let symbol = (block >> (18 - 6 * index)) & 0b11_1111;
            text.push(char::from(BASE64URL[symbol as usize]));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_sin_relleno() {
        assert_eq!(base64url(b""), "");
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(base64url(&[0_u8; 32]).len(), 43);
    }

    #[test]
    fn compara_en_tiempo_constante() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
    }

    #[test]
    fn genera_bytes_distintos() {
        assert_ne!(random_bytes::<32>().unwrap(), random_bytes::<32>().unwrap());
        assert_eq!(sha256(b"abc").len(), 32);
    }
}
