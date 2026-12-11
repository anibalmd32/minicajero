mod session_token;
mod sharing;

use std::process;

fn builder() -> tauri::Builder<tauri::Wry> {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(session_token::plugin())
        .plugin(sharing::plugin())
        .plugin(tauri_plugin_deep_link::init());
    builder
}

fn launch() -> tauri::Result<()> {
    builder()
        .invoke_handler(tauri::generate_handler![
            session_token::session_token_read,
            session_token::session_token_save,
            session_token::session_token_clear,
            sharing::print_current_page,
            sharing::share_text,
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
