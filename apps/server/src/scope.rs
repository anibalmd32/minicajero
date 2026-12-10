//! Identificadores tipados y el alcance de negocio que recibe todo repositorio de datos de negocio.

use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

macro_rules! id_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, sqlx::Type, TS)]
        #[sqlx(transparent)]
        #[ts(export, type = "string")]
        pub struct $name(pub Uuid);

        impl $name {
            /// Identificador nuevo (UUID v7).
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl<'a> rocket::request::FromParam<'a> for $name {
            type Error = &'a str;

            fn from_param(param: &'a str) -> Result<Self, Self::Error> {
                Uuid::parse_str(param).map(Self).map_err(|_| param)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

id_type!(
    /// Identificador de un negocio.
    BusinessId
);
id_type!(
    /// Identificador de un usuario.
    UserId
);
id_type!(
    /// Identificador de un dispositivo vinculado.
    DeviceId
);
id_type!(
    /// Identificador de un cliente.
    CustomerId
);
id_type!(
    /// Identificador de un producto.
    ProductId
);
id_type!(
    /// Identificador de una factura.
    InvoiceId
);
id_type!(
    /// Identificador de un abono.
    PaymentId
);

/// Negocio (y dispositivo, si lo hay) en cuyo nombre se ejecuta una operación.
/// Lo produce el guard de sesión; los servicios de alta lo crean al dar de alta el negocio o el dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusinessScope {
    business_id: BusinessId,
    device_id: Option<DeviceId>,
}

impl BusinessScope {
    /// Alcance de una petición autenticada por un dispositivo.
    pub fn for_device(business_id: BusinessId, device_id: DeviceId) -> Self {
        Self {
            business_id,
            device_id: Some(device_id),
        }
    }

    /// Alcance sin dispositivo: alta del negocio, herramientas de administración y tareas periódicas.
    pub fn system(business_id: BusinessId) -> Self {
        Self {
            business_id,
            device_id: None,
        }
    }

    pub fn business_id(&self) -> BusinessId {
        self.business_id
    }

    pub fn device_id(&self) -> Option<DeviceId> {
        self.device_id
    }
}

impl BusinessScope {
    /// El mismo negocio, ahora a nombre de un dispositivo.
    pub fn with_device(&self, device_id: DeviceId) -> Self {
        Self::for_device(self.business_id, device_id)
    }
}
