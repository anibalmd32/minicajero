use keyring::{Entry, Error};
use tauri::{AppHandle, Runtime};

const SERVICE: &str = "com.minicajero.app";
const ACCOUNT: &str = "device-session";

fn entry() -> Result<Entry, String> {
    Entry::new(SERVICE, ACCOUNT).map_err(|error| error.to_string())
}

pub fn read<R: Runtime>(_app: &AppHandle<R>) -> Result<Option<String>, String> {
    match entry()?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(Error::NoEntry) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

pub fn save<R: Runtime>(_app: &AppHandle<R>, token: &str) -> Result<(), String> {
    entry()?.set_password(token).map_err(|error| error.to_string())
}

pub fn clear<R: Runtime>(_app: &AppHandle<R>) -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
