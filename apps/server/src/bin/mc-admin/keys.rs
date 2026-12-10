use minicajero_server::errors::ApiError;
use minicajero_server::repositories::activation_keys::ActivationKeyRow;
use minicajero_server::services::activation::keys::{KeyOptions, create_key, list_keys, revoke_key};
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::cli::KeysCommand;

/// Texto del error para la terminal (el 500 lleva su causa: es una herramienta local).
pub fn describe(error: ApiError) -> String {
    match error {
        ApiError::Internal(cause) => cause,
        other => other.to_string(),
    }
}

pub fn date(value: Option<OffsetDateTime>) -> String {
    value.map_or_else(|| "-".to_owned(), |instant| instant.date().to_string())
}

fn status(key: &ActivationKeyRow) -> &'static str {
    match key {
        ActivationKeyRow { used_at: Some(_), .. } => "usada",
        ActivationKeyRow {
            revoked_at: Some(_), ..
        } => "revocada",
        ActivationKeyRow {
            expires_at: Some(expires),
            ..
        } if *expires <= OffsetDateTime::now_utc() => "vencida",
        _ => "disponible",
    }
}

async fn create(pool: &PgPool, options: KeyOptions) -> Result<(), String> {
    let key = create_key(pool, options).await.map_err(describe)?;
    println!("Clave creada (id {}). Cópiala ahora: no se vuelve a mostrar.", key.id);
    println!();
    println!("    {}", key.plaintext);
    println!();
    println!("Vence: {}", date(key.expires_at));
    Ok(())
}

async fn list(pool: &PgPool) -> Result<(), String> {
    let keys = list_keys(pool).await.map_err(describe)?;
    if keys.is_empty() {
        println!("No hay claves.");
    }
    for key in &keys {
        let email = key.email.as_deref().unwrap_or("-");
        let business = key.business_id.map_or_else(|| "-".to_owned(), |id| id.to_string());
        println!(
            "{}  {:<10}  creada {}  vence {}  cupo {}  correo {}  negocio {}",
            key.id,
            status(key),
            date(Some(key.created_at)),
            date(key.expires_at),
            key.max_devices,
            email,
            business
        );
    }
    Ok(())
}

pub async fn run(pool: &PgPool, command: KeysCommand) -> Result<(), String> {
    match command {
        KeysCommand::Create {
            email,
            max_devices,
            expires_days,
        } => {
            let options = KeyOptions {
                email,
                max_devices,
                expires_days,
            };
            create(pool, options).await
        }
        KeysCommand::List => list(pool).await,
        KeysCommand::Revoke { id } => match revoke_key(pool, id).await.map_err(describe)? {
            true => {
                println!("Clave {id} revocada.");
                Ok(())
            }
            false => Err(format!("La clave {id} no existe o ya se usó o revocó")),
        },
    }
}
