#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use rocket::local::asynchronous::Client;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::invoices::{assert_fields, customer, id_of, product, search, set_created_at, set_rate, setup, sold};

struct Seed {
    ana: String,
    jose: String,
    invoices: Vec<String>,
}

async fn mark_void(pool: &PgPool, id: &str) {
    sqlx::query("UPDATE invoices SET status = 'void', voided_at = now() WHERE id = $1::UUID")
        .bind(id)
        .execute(pool)
        .await
        .expect("anular");
}

async fn seed(pool: &PgPool, client: &Client, token: &str) -> Seed {
    set_rate(client, token, json!(40)).await;
    let ana = customer(client, token, "12345678", "Ana", "Pérez").await;
    let jose = customer(client, token, "9876543", "José", "Núñez").await;
    let pan = product(client, token, json!({ "name": "Pan", "price_usd": 1, "stock": 100 })).await;
    let items = json!([{ "product_id": pan, "quantity": 1 }]);
    let bodies = [
        json!({ "payment_type": "cash", "items": items }),
        json!({ "payment_type": "credit", "customer_id": ana, "items": items }),
        json!({ "payment_type": "credit", "customer_id": jose, "items": items }),
        json!({ "payment_type": "cash", "customer_id": jose, "items": items }),
    ];
    let mut invoices = Vec::new();
    for body in &bodies {
        invoices.push(id_of(&sold(client, token, body).await));
    }
    mark_void(pool, &invoices[3]).await;
    Seed { ana, jose, invoices }
}

async fn numbers(client: &Client, token: &str, query: &str) -> Vec<i64> {
    let (status, page) = search(client, token, query).await;
    assert_eq!(status, Status::Ok, "{page}");
    let items = page["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| item["number"].as_i64().expect("número"))
        .collect()
}

#[sqlx::test]
async fn invoices_lista_de_la_mas_reciente_a_la_mas_antigua_con_cliente_resumido(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let seed = seed(&pool, &client, &token).await;
    let (_, page) = search(&client, &token, "").await;
    assert_eq!(page["total"], 4);
    assert_eq!(numbers(&client, &token, "").await, [4, 3, 2, 1]);
    let find = |id: &str| -> Value {
        let items = page["items"].as_array().expect("items");
        items
            .iter()
            .find(|item| item["id"] == json!(id))
            .cloned()
            .expect("factura")
    };
    assert_fields(&find(&seed.invoices[0]), json!({ "customer": null, "status": "paid" }));
    let second = find(&seed.invoices[1]);
    assert_eq!(
        second["customer"],
        json!({ "id": seed.ana, "name": "Ana Pérez", "document": "V-12345678" })
    );
    assert_eq!(second["balance_usd_cents"], 100);
}

#[sqlx::test]
async fn invoices_los_totales_excluyen_las_anuladas(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    seed(&pool, &client, &token).await;
    let expected = json!({
        "invoices": 3, "voided": 1, "subtotal_usd_cents": 300, "tax_usd_cents": 0, "total_usd_cents": 300,
        "subtotal_bs_cents": 12_000, "tax_bs_cents": 0, "total_bs_cents": 12_000, "payments_usd_cents": 0,
        "collected_usd_cents": 100, "balance_usd_cents": 200
    });
    assert_eq!(search(&client, &token, "").await.1["totals"], expected);
    let void = search(&client, &token, "status=void").await.1["totals"].clone();
    let figures = (
        void["invoices"].clone(),
        void["voided"].clone(),
        void["total_usd_cents"].clone(),
        void["collected_usd_cents"].clone(),
    );
    assert_eq!(figures, (json!(0), json!(1), json!(0), json!(0)));
}

#[sqlx::test]
async fn invoices_filtra_por_estado_condicion_y_cliente(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let seed = seed(&pool, &client, &token).await;
    assert_eq!(numbers(&client, &token, "status=pending").await, [3, 2]);
    assert_eq!(numbers(&client, &token, "payment_type=cash").await, [4, 1]);
    assert_eq!(
        numbers(&client, &token, &format!("customer_id={}", seed.jose)).await,
        [4, 3]
    );
}

#[sqlx::test]
async fn invoices_busca_por_numero_nombre_sin_tildes_y_documento(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    seed(&pool, &client, &token).await;
    assert_eq!(numbers(&client, &token, "q=%232").await, [2]);
    assert_eq!(numbers(&client, &token, "q=jose%20nunez").await, [4, 3]);
    assert_eq!(numbers(&client, &token, "q=v-1234").await, [2]);
    assert_eq!(numbers(&client, &token, "q=v%201234").await, [2]);
    assert_eq!(numbers(&client, &token, "q=9876543").await, [4, 3]);
    assert_eq!(search(&client, &token, "q=nadie").await.1["total"], 0);
}

#[sqlx::test]
async fn invoices_las_fechas_son_dias_de_caracas(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let seed = seed(&pool, &client, &token).await;
    let dates = [
        "2026-10-29T03:30:00.000Z",
        "2026-10-29T04:00:00.000Z",
        "2026-10-30T03:59:59.999Z",
        "2026-11-05T12:00:00.000Z",
    ];
    for (id, date) in seed.invoices.iter().zip(dates) {
        set_created_at(&pool, id, date).await;
    }
    let ids = |page: Value| -> Vec<String> { page["items"].as_array().expect("items").iter().map(id_of).collect() };
    let only_28 = search(&client, &token, "from=2026-10-28&to=2026-10-28").await.1;
    assert_eq!(ids(only_28), [seed.invoices[0].clone()]);
    let only_29 = search(&client, &token, "from=2026-10-29&to=2026-10-29").await.1;
    assert_eq!(ids(only_29), [seed.invoices[2].clone(), seed.invoices[1].clone()]);
    assert_eq!(search(&client, &token, "from=2026-10-29").await.1["total"], 3);
    assert_eq!(
        ids(search(&client, &token, "to=2026-10-28").await.1),
        [seed.invoices[0].clone()]
    );
}
