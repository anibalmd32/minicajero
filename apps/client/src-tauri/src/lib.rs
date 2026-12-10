mod session_token;

use std::process;

fn launch() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            session_token::session_token_read,
            session_token::session_token_save,
            session_token::session_token_clear,
        ])
        .run(tauri::generate_context!())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(error) = launch() {
        eprintln!("MiniCajero no pudo abrirse: {error}");
        process::exit(1);
    }
}
