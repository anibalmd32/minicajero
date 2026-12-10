#![allow(clippy::expect_used, dead_code)]

mod support;

use minicajero_server::events::{EventBus, PendingEvents};
use minicajero_server::models::StockReason;
use minicajero_server::scope::{BusinessId, BusinessScope, ProductId};
use minicajero_server::services::stock::{StockDelta, apply_deltas};
use rocket::http::Status;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::products::setup;
use support::stock::{patch, product_with_stock, stock_of, unmatched_movements};

fn product_id(product: &Value) -> ProductId {
    ProductId(product["id"].as_str().expect("id").parse().expect("uuid"))
}

#[sqlx::test]
async fn stock_veinte_descuentos_simultaneos_sobre_10_aplican_exactamente_10(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let product = product_with_stock(&client, &token, "Pan", 10).await;
    let requests = (0..20).map(|_| patch(&client, &token, &product, json!({ "delta": -1 })));
    let statuses: Vec<Status> = futures_join(requests).await;
    let applied = statuses.iter().filter(|status| **status == Status::Ok).count();
    let rejected = statuses.iter().filter(|status| **status == Status::Conflict).count();
    assert_eq!((applied, rejected), (10, 10));
    assert_eq!(stock_of(&pool, &product).await, 0);
    assert_eq!(unmatched_movements(&pool).await, 0);
}

async fn futures_join<F>(requests: impl Iterator<Item = F>) -> Vec<Status>
where
    F: std::future::Future<Output = (Status, Value)>,
{
    let pending: Vec<_> = requests.collect();
    let mut statuses = Vec::new();
    let results = rocket::futures::future::join_all(pending).await;
    statuses.extend(results.into_iter().map(|(status, _)| status));
    statuses
}

#[sqlx::test]
async fn stock_ajustes_cruzados_sobre_dos_productos_no_dan_500(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let first = product_with_stock(&client, &token, "Uno", 100).await;
    let second = product_with_stock(&client, &token, "Dos", 100).await;
    let requests = (0..20).map(|index| {
        let product = if index % 2 == 0 { &first } else { &second };
        patch(&client, &token, product, json!({ "delta": -1 }))
    });
    let statuses = futures_join(requests).await;
    assert!(statuses.iter().all(|status| *status == Status::Ok), "{statuses:?}");
    assert_eq!(stock_of(&pool, &first).await + stock_of(&pool, &second).await, 180);
}

async fn crossed(pool: PgPool, scope: BusinessScope, ids: [ProductId; 2]) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(|error| error.to_string())?;
    let mut pending = PendingEvents::lock(&mut tx, &scope)
        .await
        .map_err(|error| error.to_string())?;
    let changes = ids
        .iter()
        .map(|id| StockDelta {
            product_id: *id,
            delta: -1,
            reason: StockReason::Sale,
            note: None,
            invoice_id: None,
        })
        .collect();
    apply_deltas(&mut tx, &mut pending, &scope, changes)
        .await
        .map_err(|error| error.to_string())?;
    rocket::tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    pending
        .commit_and_publish(tx, &EventBus::default())
        .await
        .map_err(|error| error.to_string())
}

#[sqlx::test]
async fn stock_varios_productos_en_orden_cruzado_no_se_interbloquean(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let first = product_with_stock(&client, &token, "Uno", 100).await;
    let second = product_with_stock(&client, &token, "Dos", 100).await;
    let business: uuid::Uuid = sqlx::query_scalar("SELECT business_id FROM products LIMIT 1")
        .fetch_one(&pool)
        .await
        .expect("negocio");
    let scope = BusinessScope::system(BusinessId(business));
    let (a, b) = (product_id(&first), product_id(&second));
    let tasks: Vec<_> = (0..20)
        .map(|index| {
            let order = if index % 2 == 0 { [a, b] } else { [b, a] };
            rocket::tokio::spawn(crossed(pool.clone(), scope, order))
        })
        .collect();
    for task in tasks {
        task.await.expect("tarea").expect("sin errores");
    }
    assert_eq!(
        (stock_of(&pool, &first).await, stock_of(&pool, &second).await),
        (80, 80)
    );
    assert_eq!(unmatched_movements(&pool).await, 0);
}
