#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::Status;
use serde_json::json;
use sqlx::PgPool;
use support::invoices::{search, setup};

#[sqlx::test]
async fn invoices_400_con_detalle_por_parametro_invalido(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let query = "status=x&payment_type=card&customer_id=abc&from=2026-02-30&to=ayer";
    let (status, error) = search(&client, &token, query).await;
    assert_eq!(status, Status::BadRequest);
    let expected = json!({
        "status": "Valor no permitido. Opciones: paid, pending, void",
        "payment_type": "Valor no permitido. Opciones: cash, credit",
        "customer_id": "Identificador inválido",
        "from": "Debe ser una fecha con formato AAAA-MM-DD",
        "to": "Debe ser una fecha con formato AAAA-MM-DD"
    });
    assert_eq!(error["details"], expected);
    let reversed = search(&client, &token, "from=2026-10-30&to=2026-10-29").await.1;
    assert_eq!(
        reversed["details"],
        json!({ "to": "Debe ser igual o posterior a la fecha desde" })
    );
}
