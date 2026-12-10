use serde::Serialize;
use time::OffsetDateTime;
use ts_rs::TS;

use super::cents::Cents;
use crate::models::DocType;
use crate::scope::CustomerId;

/// Cliente con su documento formateado (`V-12345678`) y su saldo pendiente en centavos de USD.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CustomerBody {
    pub id: CustomerId,
    pub first_name: String,
    pub last_name: String,
    pub doc_type: DocType,
    pub doc_number: String,
    pub document: String,
    pub phone: Option<String>,
    pub balance_usd_cents: Cents,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    #[ts(type = "string")]
    pub updated_at: OffsetDateTime,
}

/// Página del listado de clientes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CustomerPage {
    pub items: Vec<CustomerBody>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}
