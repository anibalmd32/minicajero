use minicajero_domain::dates::parse_instant;
use minicajero_server::scope::{BusinessId, BusinessScope};
use minicajero_server::services::dashboard::get_dashboard;
use minicajero_server::services::exchange_rates::RateSyncer;
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::activated_business;
use super::invoices::{id_of, set_created_at, sold};
use super::rates::FakeRates;

/// Instante fijo de las pruebas del panel, como en 1.x.
pub const NOW: &str = "2026-10-29T15:00:00.000Z";

/// Negocio con su cliente HTTP, su token y su alcance.
pub struct Panel {
    pub pool: PgPool,
    pub client: Client,
    pub token: String,
    pub scope: BusinessScope,
}

impl Panel {
    pub async fn new(pool: &PgPool) -> Self {
        let client = super::client_with(super::test_rocket(pool.clone())).await;
        Self::with_client(pool, client, "a@b.co").await
    }

    pub async fn with_client(pool: &PgPool, client: Client, email: &str) -> Self {
        let (token, activated) = activated_business(&client, pool, email).await;
        let id = activated["session"]["business"]["id"]
            .as_str()
            .expect("negocio")
            .parse()
            .expect("uuid");
        Self {
            pool: pool.clone(),
            client,
            token,
            scope: BusinessScope::system(BusinessId(id)),
        }
    }

    pub async fn dashboard(&self) -> Value {
        let syncer = RateSyncer::new(FakeRates::offline());
        let now = parse_instant(NOW).expect("fecha");
        let panel = get_dashboard(&self.pool, &syncer, &self.scope, now)
            .await
            .expect("panel");
        serde_json::to_value(panel).expect("json")
    }

    pub async fn product(&self, body: Value) -> String {
        super::invoices::product(&self.client, &self.token, body).await
    }

    pub async fn customer(&self, doc: &str, first: &str) -> String {
        super::invoices::customer(&self.client, &self.token, doc, first, "Pérez").await
    }

    pub async fn sell(&self, body: Value, created_at: &str) -> String {
        let id = id_of(&sold(&self.client, &self.token, &body).await);
        set_created_at(&self.pool, &id, created_at).await;
        id
    }

    pub async fn rate(&self, rate: Value) {
        super::invoices::set_rate(&self.client, &self.token, rate).await;
    }
}

pub fn cash(product: &str, quantity: i64) -> Value {
    json!({ "payment_type": "cash", "items": [{ "product_id": product, "quantity": quantity }] })
}

pub fn credit(customer: &str, product: &str, quantity: i64) -> Value {
    json!({ "payment_type": "credit", "customer_id": customer, "items": [{ "product_id": product, "quantity": quantity }] })
}
