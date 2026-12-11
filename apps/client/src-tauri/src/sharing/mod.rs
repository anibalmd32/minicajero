//! Imprimir la página (o guardarla como PDF) y compartir un texto con la hoja del sistema. Solo en Android: en
//! Windows y la web se usa `window.print()` y no hay botón de compartir.

use tauri::{AppHandle, Runtime};

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod unsupported;

#[cfg(target_os = "android")]
use android as native;
#[cfg(target_os = "android")]
pub use android::plugin;
#[cfg(not(target_os = "android"))]
use unsupported as native;

/// Abre el diálogo de impresión del sistema con la página actual.
#[tauri::command]
pub fn print_current_page<R: Runtime>(app: AppHandle<R>, title: String) -> Result<(), String> {
    native::print(&app, &title)
}

/// Abre la hoja de compartir del sistema con un texto.
#[tauri::command]
pub fn share_text<R: Runtime>(app: AppHandle<R>, text: String) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("No hay nada que compartir".to_owned());
    }
    native::share(&app, &text)
}
