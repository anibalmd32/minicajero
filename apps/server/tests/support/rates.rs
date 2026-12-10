use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use minicajero_domain::Rate;
use minicajero_domain::dates::parse_instant;
use minicajero_server::services::exchange_rates::dolar_api::{OfficialRate, OfficialRateSource, RateApiError};
use rocket::local::asynchronous::Client;
use sqlx::PgPool;

pub const API_DATE: &str = "2026-10-29T04:00:00.000Z";
pub const OFFLINE: &str = "Sin conexión a internet o la API de tasas no está disponible";

/// Origen de la tasa simulado: devuelve lo último que se le indicó y cuenta las consultas.
pub struct FakeRates {
    next: Mutex<Result<OfficialRate, RateApiError>>,
    calls: AtomicUsize,
    delay: Mutex<Duration>,
}

pub fn official(rate: &str, api_date: &str) -> OfficialRate {
    OfficialRate {
        rate: Rate::from_str(rate).expect("tasa"),
        api_date: parse_instant(api_date).expect("fecha"),
    }
}

impl FakeRates {
    pub fn offline() -> Arc<Self> {
        Arc::new(Self {
            next: Mutex::new(Err(RateApiError::new(OFFLINE))),
            calls: AtomicUsize::new(0),
            delay: Mutex::new(Duration::ZERO),
        })
    }

    pub fn answer(&self, rate: &str, api_date: &str) {
        *self.next.lock().expect("candado") = Ok(official(rate, api_date));
    }

    pub fn fail(&self) {
        *self.next.lock().expect("candado") = Err(RateApiError::new(OFFLINE));
    }

    pub fn slow(&self, delay: Duration) {
        *self.delay.lock().expect("candado") = delay;
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[rocket::async_trait]
impl OfficialRateSource for FakeRates {
    async fn fetch_official(&self) -> Result<OfficialRate, RateApiError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let delay = *self.delay.lock().expect("candado");
        rocket::tokio::time::sleep(delay).await;
        self.next.lock().expect("candado").clone()
    }
}

/// Cliente de pruebas con el origen simulado.
pub async fn client_with_rates(pool: &PgPool, rates: Arc<FakeRates>) -> Client {
    let rocket = minicajero_server::build_with_rates(super::test_config(), pool.clone(), rates);
    super::client_with(rocket).await
}
