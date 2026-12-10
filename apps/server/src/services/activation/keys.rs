//! Administración de claves de activación (`mc-admin keys`).

use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::db;
use crate::errors::ApiError;
use crate::repositories::activation_keys::{self, ActivationKeyRow, NewActivationKey};
use crate::security::activation_key::generate;

/// Cupo de dispositivos admitido.
pub const MAX_DEVICES_RANGE: std::ops::RangeInclusive<i32> = 1..=100;

const EXPIRES_DAYS_RANGE: std::ops::RangeInclusive<i64> = 1..=3650;

/// Opciones de una clave nueva.
pub struct KeyOptions {
    pub email: Option<String>,
    pub max_devices: i32,
    pub expires_days: Option<i64>,
}

/// Clave creada: el texto se muestra una sola vez.
pub struct CreatedKey {
    pub id: Uuid,
    pub plaintext: String,
    pub expires_at: Option<OffsetDateTime>,
}

fn bad_option(message: &str) -> ApiError {
    ApiError::BadRequest {
        message: message.to_owned(),
        details: None,
    }
}

fn check_options(options: &KeyOptions) -> Result<(), ApiError> {
    if !MAX_DEVICES_RANGE.contains(&options.max_devices) {
        return Err(bad_option("--max-devices debe estar entre 1 y 100"));
    }
    if options
        .expires_days
        .is_some_and(|days| !EXPIRES_DAYS_RANGE.contains(&days))
    {
        return Err(bad_option("--expires-days debe estar entre 1 y 3650"));
    }
    if options
        .email
        .as_deref()
        .is_some_and(|email| !email.contains('@') || email.len() > 254)
    {
        return Err(bad_option("--email no es un correo válido"));
    }
    Ok(())
}

/// Crea una clave y guarda solo su hash.
pub async fn create_key(pool: &PgPool, options: KeyOptions) -> Result<CreatedKey, ApiError> {
    check_options(&options)?;
    let key = generate()?;
    let expires_at = options
        .expires_days
        .map(|days| OffsetDateTime::now_utc() + Duration::days(days));
    let email = options.email.map(|email| email.trim().to_lowercase());
    let new_key = NewActivationKey {
        key_hash: &key.hash,
        email: email.as_deref(),
        max_devices: options.max_devices,
        expires_at,
    };
    let mut tx = db::begin(pool).await?;
    let id = activation_keys::insert(&mut tx, &new_key).await?;
    db::commit(tx).await?;
    Ok(CreatedKey {
        id,
        plaintext: key.plaintext,
        expires_at,
    })
}

/// Todas las claves, sin su texto.
pub async fn list_keys(pool: &PgPool) -> Result<Vec<ActivationKeyRow>, ApiError> {
    let mut conn = pool.acquire().await?;
    Ok(activation_keys::list_all(&mut conn).await?)
}

/// Revoca una clave sin usar.
pub async fn revoke_key(pool: &PgPool, id: Uuid) -> Result<bool, ApiError> {
    let mut tx = db::begin(pool).await?;
    let revoked = activation_keys::revoke(&mut tx, id).await?;
    db::commit(tx).await?;
    Ok(revoked)
}
