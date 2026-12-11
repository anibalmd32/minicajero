mod session_token;

use std::process;

fn builder() -> tauri::Builder<tauri::Wry> {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder.plugin(session_token::plugin());
    builder
}

fn launch() -> tauri::Result<()> {
    builder()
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
