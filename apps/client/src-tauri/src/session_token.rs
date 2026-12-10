//! Token del dispositivo en el almacén seguro del sistema (Administrador de credenciales en Windows).

const SERVICE: &str = "com.minicajero.app";
const ACCOUNT: &str = "device-session";

#[cfg(windows)]
mod store {
    use keyring::{Entry, Error};

    fn entry() -> Result<Entry, String> {
        Entry::new(super::SERVICE, super::ACCOUNT).map_err(|error| error.to_string())
    }

    pub fn read() -> Result<Option<String>, String> {
        match entry()?.get_password() {
            Ok(token) => Ok(Some(token)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn save(token: &str) -> Result<(), String> {
        entry()?.set_password(token).map_err(|error| error.to_string())
    }

    pub fn clear() -> Result<(), String> {
        match entry()?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

#[cfg(not(windows))]
mod store {
    const UNAVAILABLE: &str = "El almacén seguro no está disponible en este sistema";

    pub fn read() -> Result<Option<String>, String> {
        Err(UNAVAILABLE.to_owned())
    }

    pub fn save(_token: &str) -> Result<(), String> {
        Err(UNAVAILABLE.to_owned())
    }

    pub fn clear() -> Result<(), String> {
        Err(UNAVAILABLE.to_owned())
    }
}

/// Lee el token guardado; `None` si no hay sesión.
#[tauri::command]
pub fn session_token_read() -> Result<Option<String>, String> {
    store::read()
}

/// Guarda el token de la sesión del dispositivo.
#[tauri::command]
pub fn session_token_save(token: String) -> Result<(), String> {
    if token.is_empty() {
        return Err("El token está vacío".to_owned());
    }
    store::save(&token)
}

/// Borra el token guardado.
#[tauri::command]
pub fn session_token_clear() -> Result<(), String> {
    store::clear()
}
