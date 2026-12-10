//! Contraseñas con Argon2id y los parámetros mínimos de OWASP (19 MiB, 2 pasadas, 1 hilo).

use std::sync::OnceLock;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use rocket::tokio::task::spawn_blocking;
use tokio::sync::Semaphore;

use crate::errors::ApiError;

const MAX_CONCURRENT_HASHES: usize = 4;

static HASH_PERMITS: Semaphore = Semaphore::const_new(MAX_CONCURRENT_HASHES);

/// Longitud mínima de una contraseña.
pub const PASSWORD_MIN_LENGTH: usize = 8;

/// Longitud máxima de una contraseña.
pub const PASSWORD_MAX_LENGTH: usize = 128;

const DUMMY_PASSWORD: &str = "minicajero-sin-usuario";

fn hash_blocking(password: &str) -> Result<String, ApiError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| ApiError::Internal(format!("argon2: {error}")))
}

fn dummy_hash() -> &'static str {
    static DUMMY_HASH: OnceLock<String> = OnceLock::new();
    DUMMY_HASH.get_or_init(|| hash_blocking(DUMMY_PASSWORD).unwrap_or_default())
}

fn verify_blocking(password: &str, stored: Option<&str>) -> bool {
    let found = stored.is_some();
    let hash: &str = match stored {
        Some(stored) => stored,
        None => dummy_hash(),
    };
    let matches = PasswordHash::new(hash)
        .ok()
        .is_some_and(|hash| Argon2::default().verify_password(password.as_bytes(), &hash).is_ok());
    found && matches
}

/// Ejecuta un cálculo de Argon2 fuera del hilo de peticiones. Como mucho `MAX_CONCURRENT_HASHES` a la vez:
/// cada uno ocupa 19 MiB y una ráfaga de peticiones no debe agotar la memoria.
async fn run_limited<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, ApiError> {
    let _permit = HASH_PERMITS
        .acquire()
        .await
        .map_err(|error| ApiError::Internal(format!("argon2: {error}")))?;
    spawn_blocking(work)
        .await
        .map_err(|error| ApiError::Internal(format!("argon2: {error}")))
}

/// Hash PHC de la contraseña, calculado fuera del hilo de peticiones.
pub async fn hash_password(password: String) -> Result<String, ApiError> {
    run_limited(move || hash_blocking(&password)).await?
}

/// ¿La contraseña corresponde al hash? Sin hash (correo inexistente) gasta el mismo tiempo y responde `false`.
pub async fn verify_password(password: String, stored: Option<String>) -> Result<bool, ApiError> {
    run_limited(move || verify_blocking(&password, stored.as_deref())).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rocket::async_test]
    async fn verifica_la_contrasena_correcta() {
        let hash = hash_password("clave segura".into()).await.unwrap();
        assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        assert!(
            verify_password("clave segura".into(), Some(hash.clone()))
                .await
                .unwrap()
        );
        assert!(!verify_password("otra clave".into(), Some(hash)).await.unwrap());
        assert!(!verify_password("clave segura".into(), None).await.unwrap());
    }
}
