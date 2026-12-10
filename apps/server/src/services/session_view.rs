//! Negocio, usuario y dispositivo de una sesión, tal como los ve el cliente.

use sqlx::PgConnection;

use crate::dto::session::{SessionBody, SessionBusiness, SessionCreatedBody, SessionDevice, SessionUser};
use crate::errors::ApiError;
use crate::models::{Platform, UserRole};
use crate::repositories::{businesses, devices, users};
use crate::scope::BusinessScope;

fn session_gone() -> ApiError {
    ApiError::Unauthorized("La sesión ya no es válida".into())
}

/// Carga la sesión del dispositivo del alcance.
pub async fn load_session(conn: &mut PgConnection, scope: &BusinessScope) -> Result<SessionBody, ApiError> {
    let device_id = scope.device_id().ok_or_else(session_gone)?;
    let device = devices::find(conn, scope, device_id).await?.ok_or_else(session_gone)?;
    let business = businesses::find_identity(conn, scope).await?.ok_or_else(session_gone)?;
    let user = match device.user_id {
        Some(user_id) => users::find(conn, scope, user_id).await?,
        None => None,
    };
    Ok(SessionBody {
        business: SessionBusiness {
            id: scope.business_id(),
            name: business.name,
            max_devices: business.max_devices,
        },
        user: user.map(|user| SessionUser {
            id: user.id,
            email: user.email,
            role: UserRole::parse(&user.role).unwrap_or(UserRole::Cashier),
        }),
        device: SessionDevice {
            id: device.id,
            name: device.name,
            platform: Platform::parse(&device.platform).unwrap_or(Platform::Web),
        },
    })
}

/// Respuesta de una sesión recién creada.
pub async fn session_created(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    token: String,
) -> Result<SessionCreatedBody, ApiError> {
    let session = load_session(conn, scope).await?;
    Ok(SessionCreatedBody {
        token: Some(token),
        session,
    })
}
