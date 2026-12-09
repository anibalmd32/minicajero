use minicajero_server::repositories::{businesses, counters};
use minicajero_server::scope::BusinessScope;
use sqlx::PgPool;

/// Crea un negocio con sus contadores, como lo hará la activación.
pub async fn create_business(pool: &PgPool, name: &str) -> BusinessScope {
    let mut tx = pool.begin().await.expect("transacción");
    let id = businesses::insert(&mut tx, name, 5).await.expect("negocio");
    let scope = BusinessScope::system(id);
    counters::insert(&mut tx, &scope).await.expect("contadores");
    tx.commit().await.expect("commit");
    scope
}
