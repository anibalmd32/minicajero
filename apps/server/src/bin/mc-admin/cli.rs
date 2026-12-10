use clap::{Parser, Subcommand};
use uuid::Uuid;

/// Administración de MiniCajero: claves de activación y negocios. Usa `MC_DATABASE_URL`.
#[derive(Debug, Parser)]
#[command(name = "mc-admin", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Claves de activación.
    #[command(subcommand)]
    Keys(KeysCommand),
    /// Negocios activados.
    #[command(subcommand)]
    Businesses(BusinessesCommand),
}

#[derive(Debug, Subcommand)]
pub enum KeysCommand {
    /// Crea una clave y la muestra una sola vez.
    Create {
        /// Solo se podrá canjear con este correo.
        #[arg(long)]
        email: Option<String>,
        /// Cupo de dispositivos del negocio que se cree.
        #[arg(long, default_value_t = 5)]
        max_devices: i32,
        /// Días hasta que vence; sin este dato no vence.
        #[arg(long)]
        expires_days: Option<i64>,
    },
    /// Lista las claves (sin su texto, que no se guarda).
    List,
    /// Revoca una clave sin usar.
    Revoke {
        /// Identificador de la clave.
        id: Uuid,
    },
}

#[derive(Debug, Subcommand)]
pub enum BusinessesCommand {
    /// Lista los negocios con sus dispositivos activos.
    List,
    /// Cambia el cupo de dispositivos de un negocio.
    SetMaxDevices {
        /// Identificador del negocio.
        id: Uuid,
        /// Nuevo cupo (1 a 100).
        max: i32,
    },
}
