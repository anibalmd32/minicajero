//! Datos leídos de un respaldo de MiniCajero 1.x, con sus identificadores enteros originales.

/// Configuración de 1.x (`settings`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LegacySettings {
    pub business_name: String,
    pub rif: String,
    pub address: String,
    pub phone: String,
    pub tax_percent: String,
    pub display_currency: String,
    pub low_stock_threshold: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyCustomer {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub doc_type: String,
    pub doc_number: String,
    pub phone: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyProduct {
    pub id: i64,
    pub code: Option<String>,
    pub name: String,
    pub price_usd_cents: i64,
    pub stock: i32,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyInvoice {
    pub id: i64,
    pub number: i64,
    pub customer_id: Option<i64>,
    pub status: String,
    pub payment_type: String,
    pub rate: String,
    pub tax_percent: String,
    pub amounts: [i64; 6],
    pub notes: Option<String>,
    pub created_at: String,
    pub voided_at: Option<String>,
    pub void_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyItem {
    pub invoice_id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub quantity: i32,
    pub amounts: [i64; 4],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyPayment {
    pub invoice_id: i64,
    pub amount_usd_cents: i64,
    pub amount_bs_cents: i64,
    pub currency: String,
    pub rate: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyMovement {
    pub product_id: i64,
    pub delta: i32,
    pub stock_after: i32,
    pub reason: Option<String>,
    pub created_at: String,
}

/// Todo el respaldo, leído antes de abrir la transacción de PostgreSQL.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LegacyData {
    pub sha256: String,
    pub settings: LegacySettings,
    pub customers: Vec<LegacyCustomer>,
    pub products: Vec<LegacyProduct>,
    pub invoices: Vec<LegacyInvoice>,
    pub items: Vec<LegacyItem>,
    pub payments: Vec<LegacyPayment>,
    pub movements: Vec<LegacyMovement>,
}
