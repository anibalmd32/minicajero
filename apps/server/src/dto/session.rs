use serde::Serialize;
use ts_rs::TS;

use crate::models::{Platform, UserRole};
use crate::scope::{BusinessId, DeviceId, UserId};

/// Negocio de la sesión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SessionBusiness {
    pub id: BusinessId,
    pub name: String,
    /// Cupo de dispositivos vinculados del negocio.
    pub max_devices: i32,
}

/// Usuario de la sesión. Los dispositivos vinculados con código no tienen usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SessionUser {
    pub id: UserId,
    pub email: String,
    pub role: UserRole,
}

/// Dispositivo de la sesión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SessionDevice {
    pub id: DeviceId,
    pub name: String,
    pub platform: Platform,
}

/// Negocio, usuario y dispositivo de la sesión actual.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SessionBody {
    pub business: SessionBusiness,
    pub user: Option<SessionUser>,
    pub device: SessionDevice,
}

/// Respuesta al crear una sesión (activar, entrar o vincular).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SessionCreatedBody {
    /// Token del dispositivo para la cabecera `Authorization: Bearer`. En la web no viene: va en una cookie `HttpOnly`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub token: Option<String>,
    pub session: SessionBody,
}
