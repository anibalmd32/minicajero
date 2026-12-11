//! Token del dispositivo en el almacén seguro del sistema: Administrador de credenciales en Windows y
//! Android Keystore en Android.

use tauri::{AppHandle, Runtime};

#[cfg(target_os = "android")]
mod android;
#[cfg(not(any(windows, target_os = "android")))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "android")]
use android as store;
#[cfg(target_os = "android")]
pub use android::plugin;
#[cfg(not(any(windows, target_os = "android")))]
use unsupported as store;
#[cfg(windows)]
use windows as store;

/// Lee el token guardado; `None` si no hay sesión.
#[tauri::command]
pub fn session_token_read<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, String> {
    store::read(&app)
}

/// Guarda el token de la sesión del dispositivo.
#[tauri::command]
pub fn session_token_save<R: Runtime>(app: AppHandle<R>, token: String) -> Result<(), String> {
    if token.is_empty() {
        return Err("El token está vacío".to_owned());
    }
    store::save(&app, &token)
}

/// Borra el token guardado.
#[tauri::command]
pub fn session_token_clear<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    store::clear(&app)
}
