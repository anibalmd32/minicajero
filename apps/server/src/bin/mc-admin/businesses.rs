use minicajero_server::scope::BusinessId;
use minicajero_server::services::businesses_admin::{list_businesses, set_max_devices};
use sqlx::PgPool;

use crate::cli::BusinessesCommand;
use crate::keys::{date, describe};

async fn list(pool: &PgPool) -> Result<(), String> {
    let businesses = list_businesses(pool).await.map_err(describe)?;
    if businesses.is_empty() {
        println!("No hay negocios.");
    }
    for business in &businesses {
        println!(
            "{}  dispositivos {}/{}  creado {}  {}",
            business.id,
            business.active_devices,
            business.max_devices,
            date(Some(business.created_at)),
            business.name
        );
    }
    Ok(())
}

pub async fn run(pool: &PgPool, command: BusinessesCommand) -> Result<(), String> {
    match command {
        BusinessesCommand::List => list(pool).await,
        BusinessesCommand::SetMaxDevices { id, max } => {
            match set_max_devices(pool, BusinessId(id), max).await.map_err(describe)? {
                true => {
                    println!("Cupo del negocio {id}: {max} dispositivos.");
                    Ok(())
                }
                false => Err(format!("El negocio {id} no existe")),
            }
        }
    }
}
