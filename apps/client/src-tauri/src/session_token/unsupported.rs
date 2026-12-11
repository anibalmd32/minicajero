use tauri::{AppHandle, Runtime};

const UNAVAILABLE: &str = "El almacén seguro no está disponible en este sistema";

pub fn read<R: Runtime>(_app: &AppHandle<R>) -> Result<Option<String>, String> {
    Err(UNAVAILABLE.to_owned())
}

pub fn save<R: Runtime>(_app: &AppHandle<R>, _token: &str) -> Result<(), String> {
    Err(UNAVAILABLE.to_owned())
}

pub fn clear<R: Runtime>(_app: &AppHandle<R>) -> Result<(), String> {
    Err(UNAVAILABLE.to_owned())
}
