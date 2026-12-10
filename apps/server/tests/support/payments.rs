use std::sync::atomic::{AtomicUsize, Ordering};

use rocket::http::{Method, Status};
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::auth::{send, send_json};
use super::invoices::{customer, id_of, product, set_rate, sold};

static PRODUCTS: AtomicUsize = AtomicUsize::new(0);

/// Negocio con tasa 36,5 y la clienta Ana Pérez, como `createPaymentsFixture` de 1.x.
pub struct Fixture {
    pub client: Client,
    pub token: String,
    pub customer: String,
}

impl Fixture {
    pub async fn new(pool: &PgPool) -> Self {
        let (client, token) = super::invoices::setup(pool).await;
        set_rate(&client, &token, json!(36.5)).await;
        let customer = customer(&client, &token, "12345678", "Ana", "Pérez").await;
        Self {
            client,
            token,
            customer,
        }
    }

    pub async fn set_rate(&self, rate: Value) {
        set_rate(&self.client, &self.token, rate).await;
    }

    /// Vende un producto nuevo de `price_usd` (fiado por defecto) y devuelve el id de la factura.
    pub async fn sale(&self, price_usd: Value, payment_type: &str, customer: Option<&str>) -> String {
        let name = format!("Producto {}", PRODUCTS.fetch_add(1, Ordering::SeqCst));
        let body = json!({ "name": name, "price_usd": price_usd, "stock": 10 });
        let product = product(&self.client, &self.token, body).await;
        let items = json!([{ "product_id": product, "quantity": 1 }]);
        let body = json!({ "payment_type": payment_type, "customer_id": customer, "items": items });
        id_of(&sold(&self.client, &self.token, &body).await)
    }

    pub async fn credit(&self, price_usd: Value) -> String {
        self.sale(price_usd, "credit", Some(&self.customer.clone())).await
    }

    pub async fn pay(&self, invoice: &str, body: Value) -> (Status, Value) {
        let path = format!("/api/v1/invoices/{invoice}/payments");
        send_json(&self.client, Method::Post, &path, &self.token, &body).await
    }

    pub async fn paid(&self, invoice: &str, body: Value) -> Value {
        let (status, result) = self.pay(invoice, body).await;
        assert_eq!(status, Status::Created, "{result}");
        result
    }

    pub async fn pay_all(&self, body: Value) -> (Status, Value) {
        let path = format!("/api/v1/customers/{}/payments", self.customer);
        send_json(&self.client, Method::Post, &path, &self.token, &body).await
    }

    pub async fn invoice(&self, id: &str) -> Value {
        super::invoices::get(&self.client, &self.token, id).await.1
    }

    pub async fn balance(&self) -> i64 {
        let path = format!("/api/v1/customers/{}", self.customer);
        send(&self.client, Method::Get, &path, &self.token).await.1["balance_usd_cents"]
            .as_i64()
            .expect("saldo")
    }

    pub async fn delete(&self, payment: &str) -> (Status, Value) {
        send(
            &self.client,
            Method::Delete,
            &format!("/api/v1/payments/{payment}"),
            &self.token,
        )
        .await
    }

    pub async fn void(&self, invoice: &str) {
        let path = format!("/api/v1/invoices/{invoice}/void");
        assert_eq!(send(&self.client, Method::Post, &path, &self.token).await.0, Status::Ok);
    }

    pub async fn statement(&self, customer: &str) -> (Status, Value) {
        let path = format!("/api/v1/customers/{customer}/statement");
        send(&self.client, Method::Get, &path, &self.token).await
    }
}

/// Bs que equivalen a `usd_cents` con la tasa, redondeados como el dominio.
pub fn usd_to_bs(usd_cents: i64, rate: &str) -> i64 {
    use std::str::FromStr;
    let rate = minicajero_domain::Rate::from_str(rate).expect("tasa");
    minicajero_domain::money::usd_to_bs(minicajero_domain::money::UsdCents(usd_cents), rate)
        .expect("bs")
        .0
}

/// Monto en unidades (Bs o USD) a partir de céntimos, como número JSON exacto.
pub fn units(cents: i64) -> Value {
    serde_json::from_str(&format!("{}.{:02}", cents / 100, cents % 100)).expect("número")
}
