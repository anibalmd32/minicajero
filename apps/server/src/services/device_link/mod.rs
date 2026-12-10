//! Vínculo de dispositivos: un dispositivo con sesión crea un código y otro lo canjea para unirse al negocio.

mod input;

use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

pub use input::{LinkInput, parse_link};

use crate::db::{self, Tx};
use crate::dto::devices::LinkCodeBody;
use crate::dto::session::SessionCreatedBody;
use crate::errors::ApiError;
use crate::events::{EventBus, PendingEvents};
use crate::models::DeviceOrigin;
use crate::repositories::link_codes::{self, ClaimedCode, CodeState};
use crate::scope::BusinessScope;
use crate::security::attempt_limiter::AttemptLimiter;
use crate::security::link_code::{generate, hash_input};
use crate::services::device_sessions::{AuthenticatedDevice, DeviceRequest, issue_and_announce};
use crate::services::session_view::session_created;

const CODE_LIFETIME: Duration = Duration::minutes(10);

fn unusable() -> ApiError {
    ApiError::Conflict {
        message: "El código no es válido o ya se usó".into(),
        details: None,
    }
}

fn expired() -> ApiError {
    ApiError::Conflict {
        message: "El código venció. Genera uno nuevo en el otro dispositivo".into(),
        details: None,
    }
}

/// Crea un código nuevo para el dispositivo y anula el anterior.
pub async fn create_link_code(
    pool: &PgPool,
    device: &AuthenticatedDevice,
    public_url: &str,
) -> Result<LinkCodeBody, ApiError> {
    let code = generate()?;
    let expires_at = OffsetDateTime::now_utc() + CODE_LIFETIME;
    let mut tx = db::begin(pool).await?;
    link_codes::replace_open(&mut tx, &device.scope, device.device_id, &code.hash, expires_at).await?;
    db::commit(tx).await?;
    Ok(LinkCodeBody {
        url: format!("{public_url}/vincular#c={}", code.plaintext),
        code: code.plaintext,
        expires_at,
    })
}

async fn claim_code(tx: &mut Tx, code_hash: &[u8]) -> Result<(ClaimedCode, PendingEvents), LinkFailure> {
    let business = link_codes::find_business(tx, code_hash).await?;
    let pending = match business {
        Some(business) => Some(PendingEvents::lock(tx, &BusinessScope::system(business)).await?),
        None => None,
    };
    match (link_codes::claim(tx, code_hash).await?, pending) {
        (Some(claimed), Some(pending)) if Some(claimed.business_id) == business => Ok((claimed, pending)),
        _ => {
            let state = link_codes::unclaimable_state(tx, code_hash).await?;
            let error = if state == Some(CodeState::Expired) {
                expired()
            } else {
                unusable()
            };
            Err(LinkFailure::Code(error))
        }
    }
}

async fn redeem(pool: &PgPool, bus: &EventBus, input: LinkInput) -> Result<SessionCreatedBody, LinkFailure> {
    let code_hash = hash_input(&input.code).ok_or_else(|| LinkFailure::Code(unusable()))?;
    let mut tx = db::begin(pool).await?;
    let (claimed, mut pending) = claim_code(&mut tx, &code_hash).await?;
    let scope = BusinessScope::system(claimed.business_id);
    let request = DeviceRequest {
        user_id: None,
        name: &input.device_name,
        platform: input.platform,
        origin: DeviceOrigin::Link,
    };
    let session = issue_and_announce(&mut tx, &mut pending, &scope, &request).await?;
    let scope = scope.with_device(session.device_id);
    link_codes::set_used_by(&mut tx, &scope, claimed.id, session.device_id).await?;
    let body = session_created(&mut tx, &scope, session.token).await?;
    pending.commit_and_publish(tx, bus).await?;
    Ok(body)
}

/// Por qué falló un canje: el código (cuenta para el límite de intentos) u otra causa.
enum LinkFailure {
    Code(ApiError),
    Other(ApiError),
}

impl From<ApiError> for LinkFailure {
    fn from(error: ApiError) -> Self {
        Self::Other(error)
    }
}

impl From<sqlx::Error> for LinkFailure {
    fn from(error: sqlx::Error) -> Self {
        Self::Other(error.into())
    }
}

/// Canjea un código y devuelve la sesión del dispositivo nuevo (con el límite de dispositivos del negocio).
/// Cada código inválido, usado o vencido cuenta como fallo de la IP; con 5 fallos en 10 minutos responde 429.
pub async fn link_device(
    pool: &PgPool,
    bus: &EventBus,
    limiter: &AttemptLimiter,
    client_ip: &str,
    input: LinkInput,
) -> Result<SessionCreatedBody, ApiError> {
    limiter
        .try_reserve(client_ip)
        .map_err(|retry_after_seconds| ApiError::RateLimited { retry_after_seconds })?;
    match redeem(pool, bus, input).await {
        Ok(body) => {
            limiter.release(client_ip);
            Ok(body)
        }
        Err(LinkFailure::Code(error)) => Err(error),
        Err(LinkFailure::Other(error)) => {
            limiter.release(client_ip);
            Err(error)
        }
    }
}
