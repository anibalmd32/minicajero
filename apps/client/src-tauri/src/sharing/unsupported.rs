use tauri::{AppHandle, Runtime};

const UNAVAILABLE: &str = "Esta función solo está en la app de Android";

pub fn print<R: Runtime>(_app: &AppHandle<R>, _title: &str) -> Result<(), String> {
    Err(UNAVAILABLE.to_owned())
}

pub fn share<R: Runtime>(_app: &AppHandle<R>, _text: &str) -> Result<(), String> {
    Err(UNAVAILABLE.to_owned())
}
