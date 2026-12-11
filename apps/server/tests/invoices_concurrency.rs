#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::futures::future::join_all;
use rocket::http::{Method, Status};
use serde_json::json;
use sqlx::PgPool;
use support::invoices::{
    PATH, cash_sale, event_count, id_of, invoice_count, product, sell, set_rate, setup, sold, stock,
};
use support::keyed::{new_key, send_keyed};

#[sqlx::test]
async fn invoices_dos_ventas_simultaneas_por_la_ultima_unidad_registran_una(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 1 })).await;
    let body = cash_sale(&pan, 1);
    let (first, second) = rocket::tokio::join!(sell(&client, &token, &body), sell(&client, &token, &body));
    let mut statuses = [first.0, second.0];
    statuses.sort_by_key(|status| status.code);
    assert_eq!(statuses, [Status::Created, Status::Conflict]);
    assert_eq!((stock(&client, &token, &pan).await, invoice_count(&pool).await), (0, 1));
}

#[sqlx::test]
async fn invoices_treinta_ventas_simultaneas_reciben_los_numeros_1_a_30(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 100 })).await;
    let body = cash_sale(&pan, 1);
    let results = join_all((0..30).map(|_| sell(&client, &token, &body))).await;
    let mut numbers: Vec<i64> = results
        .iter()
        .map(|(status, invoice)| {
            assert_eq!(*status, Status::Created, "{invoice}");
            invoice["number"].as_i64().expect("número")
        })
        .collect();
    numbers.sort_unstable();
    assert_eq!(numbers, (1..=30).collect::<Vec<i64>>());
    assert_eq!(stock(&client, &token, &pan).await, 70);
    let movements: i64 = sqlx::query_scalar("SELECT count(*) FROM stock_movements WHERE reason = 'sale'")
        .fetch_one(&pool)
        .await
        .expect("movimientos");
    assert_eq!(movements, 30);
}

async fn fail_lines_named_falla(pool: &PgPool) {
    let function = "CREATE FUNCTION fail_items() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
           IF NEW.product_name = 'Falla' THEN RAISE EXCEPTION 'falla simulada'; END IF; RETURN NEW; END $$";
    sqlx::query(function).execute(pool).await.expect("función");
    sqlx::query("CREATE TRIGGER fail_items BEFORE INSERT ON invoice_items FOR EACH ROW EXECUTE FUNCTION fail_items()")
        .execute(pool)
        .await
        .expect("disparador");
}

#[sqlx::test]
async fn invoices_una_venta_fallida_no_consume_numero_ni_stock_ni_eventos(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let falla = product(&client, &token, json!({ "name": "Falla", "price_usd": 1, "stock": 5 })).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    fail_lines_named_falla(&pool).await;
    let events = event_count(&pool).await;
    let (status, _) = sell(&client, &token, &cash_sale(&falla, 2)).await;
    assert_eq!(status, Status::InternalServerError);
    assert_eq!(
        (stock(&client, &token, &falla).await, invoice_count(&pool).await),
        (5, 0)
    );
    assert_eq!(event_count(&pool).await, events);
    let counter: i64 = sqlx::query_scalar("SELECT invoice_number FROM business_counters")
        .fetch_one(&pool)
        .await
        .expect("contador");
    assert_eq!(counter, 0);
    assert_eq!(sold(&client, &token, &cash_sale(&pan, 1)).await["number"], 1);
}

#[sqlx::test]
async fn invoices_reintento_con_la_misma_clave_devuelve_la_misma_factura(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let (key, body) = (new_key(), cash_sale(&pan, 2));
    let first = send_keyed(&client, Method::Post, PATH, &token, &key, Some(&body)).await;
    let events = event_count(&pool).await;
    let again = send_keyed(&client, Method::Post, PATH, &token, &key, Some(&body)).await;
    assert_eq!(
        (first.status, again.status, again.replayed),
        (Status::Created, Status::Created, true)
    );
    assert_eq!(id_of(&first.body), id_of(&again.body));
    assert_eq!(again.body["number"], 1);
    assert_eq!((invoice_count(&pool).await, event_count(&pool).await), (1, events));
    assert_eq!(stock(&client, &token, &pan).await, 3);
}

#[sqlx::test]
async fn invoices_la_venta_registra_invoice_created_y_un_stock_moved_por_producto(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    set_rate(&client, &token, json!(40)).await;
    let pan = product(&client, &token, json!({ "name": "Pan", "price_usd": 1, "stock": 5 })).await;
    let queso = product(&client, &token, json!({ "name": "Queso", "price_usd": 2, "stock": 5 })).await;
    let before = event_count(&pool).await;
    let body = json!({ "payment_type": "cash", "items": [{ "product_id": pan, "quantity": 1 }, { "product_id": queso, "quantity": 2 }] });
    let invoice = sold(&client, &token, &body).await;
    let types: Vec<(String, serde_json::Value)> =
        sqlx::query_as("SELECT type, payload FROM business_events WHERE seq > $1 ORDER BY seq")
            .bind(before)
            .fetch_all(&pool)
            .await
            .expect("eventos");
    let names: Vec<&str> = types.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["invoice.created", "stock.moved", "stock.moved"]);
    assert_eq!(types[0].1["id"], invoice["id"]);
    assert_eq!(types[0].1["total_usd_cents"], 500);
    assert!(
        types[1..].iter().all(
            |(_, payload)| payload["invoice_id"] == invoice["id"] && payload["invoice_number"] == invoice["number"]
        )
    );
}
