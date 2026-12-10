use std::net::TcpListener;
use std::time::Duration;

use minicajero_server::build;
use minicajero_server::config::AppConfig;
use minicajero_server::events::{Event, EventBus, PendingEvents};
use minicajero_server::scope::BusinessScope;
use rocket::Shutdown;
use sqlx::PgPool;

/// Servidor real escuchando en un puerto local, para probar el WebSocket.
pub struct LiveServer {
    pub port: u16,
    pub bus: EventBus,
    shutdown: Shutdown,
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("puerto libre");
    listener.local_addr().expect("dirección").port()
}

impl LiveServer {
    pub async fn start(pool: &PgPool) -> Self {
        let port = free_port();
        let config = AppConfig {
            port,
            allowed_origins: vec!["tauri://localhost".to_owned()],
            ..super::test_config()
        };
        let rocket = build(config, pool.clone()).ignite().await.expect("ignite");
        let bus = rocket.state::<EventBus>().expect("bus").clone();
        let shutdown = rocket.shutdown();
        rocket::tokio::spawn(rocket.launch());
        for _ in 0..50 {
            if rocket::tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .is_ok()
            {
                break;
            }
            rocket::tokio::time::sleep(Duration::from_millis(20)).await;
        }
        Self { port, bus, shutdown }
    }

    /// Escribe un evento en una transacción propia y lo difunde tras el `COMMIT`, como un servicio.
    pub async fn emit(&self, pool: &PgPool, scope: &BusinessScope, event: Event) {
        let mut tx = pool.begin().await.expect("transacción");
        let mut pending = PendingEvents::lock(&mut tx, scope).await.expect("contador");
        pending.record(&mut tx, scope, event).await.expect("evento");
        pending.commit_and_publish(tx, &self.bus).await.expect("commit");
    }
}

impl Drop for LiveServer {
    fn drop(&mut self) {
        self.shutdown.clone().notify();
    }
}
