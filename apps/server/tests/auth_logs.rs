#![allow(clippy::expect_used, dead_code)]

mod support;

use std::io::Write;
use std::sync::{Arc, Mutex};

use rocket::http::{Method, Status};
use sqlx::PgPool;
use support::auth::{PASSWORD, activate, activation_body, login, login_body, new_key, send};

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("registro").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("registro")).into_owned()
    }
}

#[sqlx::test]
async fn auth_los_registros_no_contienen_claves_tokens_ni_contrasenas(pool: PgPool) {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let client = support::client_with(support::test_rocket(pool.clone())).await;
    let key = new_key(&pool).await;
    let (_, activated) = activate(&client, &activation_body(&key, "ana@b.co")).await;
    let (_, logged) = login(&client, &login_body("ana@b.co", PASSWORD, "android")).await;
    let token = logged["token"].as_str().expect("token");
    assert_eq!(
        send(&client, Method::Get, "/api/v1/auth/session", token).await.0,
        Status::Ok
    );
    let logs = captured.text();
    assert!(logs.contains("/api/v1/auth/session"), "se registraron las peticiones");
    let secrets = [&key[3..], token, activated["token"].as_str().expect("token"), PASSWORD];
    for secret in secrets {
        assert!(!logs.contains(secret), "el registro contiene un secreto");
    }
}
