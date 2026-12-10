//! Canje de una clave de activación: crea negocio, contadores, dueño y primer dispositivo en una transacción.

mod input;
pub mod keys;

use sqlx::{PgConnection, PgPool};

pub use input::{ActivateInput, parse_activate};

use crate::db;
use crate::dto::session::SessionCreatedBody;
use crate::errors::{ApiError, ErrorDetails, is_unique_violation};
use crate::events::{EventBus, PendingEvents};
use crate::models::{DeviceOrigin, UserRole};
use crate::repositories::activation_keys::{self, ClaimedKey};
use crate::repositories::{businesses, counters, users};
use crate::scope::{BusinessScope, UserId};
use crate::security::activation_key::hash_input;
use crate::security::password::hash_password;
use crate::services::device_sessions::{DeviceRequest, issue_and_announce};
use crate::services::session_view::session_created;

const INVALID_KEY: &str = "La clave de activación no es válida o ya se usó";
const EMAIL_TAKEN: &str = "Ya hay una cuenta con este correo";
const USERS_EMAIL_INDEX: &str = "users_email_key";

fn invalid_key() -> ApiError {
    ApiError::Conflict {
        message: INVALID_KEY.into(),
        details: Some(ErrorDetails::from([("key".to_owned(), INVALID_KEY.to_owned())])),
    }
}

fn email_taken() -> ApiError {
    ApiError::Conflict {
        message: EMAIL_TAKEN.into(),
        details: Some(ErrorDetails::from([("email".to_owned(), EMAIL_TAKEN.to_owned())])),
    }
}

/// Canjea la clave. Un segundo canje (también simultáneo) responde 409 sin revelar si la clave existe.
pub async fn activate(pool: &PgPool, bus: &EventBus, input: ActivateInput) -> Result<SessionCreatedBody, ApiError> {
    let key_hash = hash_input(&input.key).ok_or_else(invalid_key)?;
    if !activation_keys::is_claimable(&mut *pool.acquire().await?, &key_hash).await? {
        return Err(invalid_key());
    }
    let password_hash = hash_password(input.password.clone()).await?;
    let mut tx = db::begin(pool).await?;
    let claimed = activation_keys::claim(&mut tx, &key_hash)
        .await?
        .ok_or_else(invalid_key)?;
    if claimed
        .email
        .as_deref()
        .is_some_and(|email| !email.eq_ignore_ascii_case(&input.email))
    {
        return Err(invalid_key());
    }
    if users::email_exists(&mut tx, &input.email).await? {
        return Err(email_taken());
    }
    let (scope, user_id) = create_account(&mut tx, &input, &claimed, &password_hash).await?;
    let mut pending = PendingEvents::default();
    let session = issue_and_announce(&mut tx, &mut pending, &scope, &owner_device(&input, user_id)).await?;
    let body = session_created(&mut tx, &scope.with_device(session.device_id), session.token).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(body)
}

async fn create_account(
    conn: &mut PgConnection,
    input: &ActivateInput,
    claimed: &ClaimedKey,
    password_hash: &str,
) -> Result<(BusinessScope, UserId), ApiError> {
    let business_id = businesses::insert(conn, &input.business_name, claimed.max_devices).await?;
    let scope = BusinessScope::system(business_id);
    counters::insert(conn, &scope).await?;
    activation_keys::attach_business(conn, claimed.id, business_id).await?;
    let user_id = users::insert(conn, &scope, &input.email, password_hash, UserRole::Owner)
        .await
        .map_err(|error| match is_unique_violation(&error, USERS_EMAIL_INDEX) {
            true => email_taken(),
            false => error.into(),
        })?;
    Ok((scope, user_id))
}

fn owner_device(input: &ActivateInput, user_id: UserId) -> DeviceRequest<'_> {
    DeviceRequest {
        user_id: Some(user_id),
        name: &input.device_name,
        platform: input.platform,
        origin: DeviceOrigin::Activation,
    }
}
