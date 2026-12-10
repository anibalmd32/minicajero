use minicajero_server::scope::{BusinessId, DeviceId};
use minicajero_server::services::account_admin::{list_devices, reset_password, revoke_device};
use sqlx::PgPool;

use crate::cli::DevicesCommand;
use crate::keys::{date, describe};

pub async fn reset(pool: &PgPool, email: &str) -> Result<(), String> {
    let Some(reset) = reset_password(pool, email).await.map_err(describe)? else {
        return Err(format!("No hay ningún usuario con el correo {email}"));
    };
    println!("Contraseña temporal de {email}. Cópiala ahora: no se vuelve a mostrar.");
    println!();
    println!("    {}", reset.temporary_password);
    println!();
    println!(
        "Se cerraron {} dispositivos. El dueño debe entrar con ella y cambiarla en Configuración.",
        reset.revoked_devices
    );
    Ok(())
}

async fn list(pool: &PgPool, business: BusinessId) -> Result<(), String> {
    let devices = list_devices(pool, business).await.map_err(describe)?;
    if devices.is_empty() {
        println!("El negocio no tiene dispositivos activos.");
    }
    for device in &devices {
        println!(
            "{}  {:<8}  último uso {}  {}",
            device.id,
            device.platform,
            date(Some(device.last_seen_at)),
            device.name
        );
    }
    Ok(())
}

async fn revoke(pool: &PgPool, id: DeviceId) -> Result<(), String> {
    match revoke_device(pool, id).await.map_err(describe)? {
        true => {
            println!("Dispositivo {id} revocado. Si estaba conectado, se cierra en menos de 30 segundos.");
            Ok(())
        }
        false => Err(format!("El dispositivo {id} no existe o ya estaba revocado")),
    }
}

pub async fn run(pool: &PgPool, command: DevicesCommand) -> Result<(), String> {
    match command {
        DevicesCommand::List { business } => list(pool, BusinessId(business)).await,
        DevicesCommand::Revoke { id } => revoke(pool, DeviceId(id)).await,
    }
}
