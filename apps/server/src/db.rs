use std::time::Duration;

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};

use crate::errors::ApiError;

/// Transacción que los servicios abren y pasan a los repositorios. Si se suelta sin `commit`, se revierte.
pub type Tx = Transaction<'static, Postgres>;

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

const MAX_CONNECTIONS: u32 = 10;
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);
/// Tiempo máximo de cada consulta: ninguna petición queda colgada de la base.
const STATEMENT_TIMEOUT: &str = "15s";

pub fn lazy_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let options = database_url
        .parse::<PgConnectOptions>()?
        .options([("statement_timeout", STATEMENT_TIMEOUT)]);
    Ok(PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect_lazy_with(options))
}

/// Aplica las migraciones pendientes. Falla si la base tiene migraciones que esta versión no conoce.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    MIGRATOR.run(pool).await
}

pub async fn begin(pool: &PgPool) -> Result<Tx, ApiError> {
    Ok(pool.begin().await?)
}

pub async fn commit(tx: Tx) -> Result<(), ApiError> {
    Ok(tx.commit().await?)
}
