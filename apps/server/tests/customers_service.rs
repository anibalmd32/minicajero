#![allow(clippy::expect_used, dead_code)]

mod support;

use rocket::http::{Method, Status};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::auth::{send, send_json};
use support::customers::{PATH, create, created, fake_function, juan, setup, with};

#[sqlx::test]
async fn customers_crea_consulta_actualiza_y_elimina(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let customer = created(&client, &token, with(juan(), json!({ "phone": "0414 555 1234" }))).await;
    assert_eq!(customer["first_name"], "Juan Carlos");
    assert_eq!(
        (customer["doc_number"].clone(), customer["document"].clone()),
        (json!("12345678"), json!("V-12345678"))
    );
    assert_eq!(
        (customer["phone"].clone(), customer["balance_usd_cents"].clone()),
        (json!("04145551234"), json!(0))
    );
    let path = format!("{PATH}/{}", customer["id"].as_str().expect("id"));
    assert_eq!(send(&client, Method::Get, &path, &token).await.1, customer);
    let body = with(juan(), json!({ "first_name": "Juan", "phone": null }));
    let (status, updated) = send_json(&client, Method::Put, &path, &token, &body).await;
    assert_eq!(
        (status, updated["first_name"].clone(), updated["phone"].clone()),
        (Status::Ok, json!("Juan"), Value::Null)
    );
}

#[sqlx::test]
async fn customers_eliminado_responde_404(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let customer = created(&client, &token, juan()).await;
    let path = format!("{PATH}/{}", customer["id"].as_str().expect("id"));
    assert_eq!(send(&client, Method::Delete, &path, &token).await.0, Status::NoContent);
    let (status, body) = send(&client, Method::Get, &path, &token).await;
    assert_eq!(
        (status, body["error"].clone()),
        (Status::NotFound, json!("Cliente no encontrado"))
    );
    assert_eq!(send(&client, Method::Delete, &path, &token).await.0, Status::NotFound);
    assert_eq!(
        send_json(&client, Method::Put, &path, &token, &juan()).await.0,
        Status::NotFound
    );
}

#[sqlx::test]
async fn customers_409_con_detalle_si_el_documento_existe(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let first = created(&client, &token, juan()).await;
    let other = created(&client, &token, with(juan(), json!({ "doc_number": "87654321" }))).await;
    let (status, body) = create(&client, &token, with(juan(), json!({ "doc_number": "12345678" }))).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(body["error"], "Ya existe un cliente con el documento V-12345678");
    assert!(
        body["details"]["doc_number"]
            .as_str()
            .expect("detalle")
            .contains("V-12345678")
    );
    let other_path = format!("{PATH}/{}", other["id"].as_str().expect("id"));
    assert_eq!(
        send_json(&client, Method::Put, &other_path, &token, &juan()).await.0,
        Status::Conflict
    );
    let first_path = format!("{PATH}/{}", first["id"].as_str().expect("id"));
    assert_eq!(
        send_json(&client, Method::Put, &first_path, &token, &juan()).await.0,
        Status::Ok
    );
    let foreign = created(&client, &token, with(juan(), json!({ "doc_type": "E" }))).await;
    assert_eq!(foreign["document"], "E-12345678");
}

#[sqlx::test]
async fn customers_el_rif_conserva_su_identidad(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let company = json!({ "first_name": "Inversiones", "last_name": "Delta", "doc_type": "J" });
    let rif = created(
        &client,
        &token,
        with(company.clone(), json!({ "doc_number": "J-01234567-8" })),
    )
    .await;
    assert_eq!(
        (rif["doc_number"].clone(), rif["document"].clone()),
        (json!("012345678"), json!("J-01234567-8"))
    );
    let other = created(
        &client,
        &token,
        with(company.clone(), json!({ "doc_number": "J-12345678-0" })),
    )
    .await;
    assert_eq!(other["document"], "J-12345678-0");
    let (status, _) = create(&client, &token, with(company, json!({ "doc_number": "J-1234567-8" }))).await;
    assert_eq!(status, Status::Conflict);
}

#[sqlx::test]
async fn customers_no_elimina_clientes_con_facturas(pool: PgPool) {
    let (client, token) = setup(&pool).await;
    let customer = created(&client, &token, juan()).await;
    fake_function(&pool, "customer_invoice_count", "SELECT 2::BIGINT").await;
    let path = format!("{PATH}/{}", customer["id"].as_str().expect("id"));
    let (status, body) = send(&client, Method::Delete, &path, &token).await;
    assert_eq!(status, Status::Conflict);
    assert_eq!(
        body["error"],
        "No se puede eliminar el cliente porque tiene 2 facturas registradas"
    );
    assert_eq!(send(&client, Method::Get, &path, &token).await.0, Status::Ok);
}

#[sqlx::test]
async fn customers_el_mismo_documento_en_dos_negocios_y_aislamiento(pool: PgPool) {
    let (client, token_a) = setup(&pool).await;
    let (token_b, _) = support::auth::activated_business(&client, &pool, "b@b.co").await;
    let customer_a = created(&client, &token_a, juan()).await;
    created(&client, &token_b, juan()).await;
    let path = format!("{PATH}/{}", customer_a["id"].as_str().expect("id"));
    assert_eq!(send(&client, Method::Get, &path, &token_b).await.0, Status::NotFound);
    let renamed = with(juan(), json!({ "first_name": "Intruso" }));
    assert_eq!(
        send_json(&client, Method::Put, &path, &token_b, &renamed).await.0,
        Status::NotFound
    );
    assert_eq!(send(&client, Method::Delete, &path, &token_b).await.0, Status::NotFound);
    let (_, list_b) = send(&client, Method::Get, PATH, &token_b).await;
    assert_eq!(list_b["total"], 1);
    assert_ne!(list_b["items"][0]["id"], customer_a["id"]);
    assert_eq!(
        send(&client, Method::Get, &path, &token_a).await.1["first_name"],
        "Juan Carlos"
    );
}
