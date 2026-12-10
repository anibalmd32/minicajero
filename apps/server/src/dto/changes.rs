use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::models::ChangeAction;

/// Contenido de `customer.changed` y `product.changed`: qué registro cambió y cómo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EntityChangedPayload {
    #[ts(type = "string")]
    pub id: Uuid,
    pub action: ChangeAction,
}
