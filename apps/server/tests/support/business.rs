use minicajero_server::repositories::businesses;
use minicajero_server::scope::BusinessScope;
use sqlx::PgPool;

/// Crea un negocio; el disparador de la base crea sus contadores.
pub async fn create_business(pool: &PgPool, name: &str) -> BusinessScope {
    let mut tx = pool.begin().await.expect("transacción");
    let id = businesses::insert(&mut tx, name, 5).await.expect("negocio");
    let scope = BusinessScope::system(id);
    tx.commit().await.expect("commit");
    scope
}
