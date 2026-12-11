use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime};

const PLUGIN_PACKAGE: &str = "com.minicajero.app";
const PLUGIN_CLASS: &str = "SecureSessionPlugin";
const UNAVAILABLE: &str = "El almacén seguro no está disponible";

struct Vault<R: Runtime>(PluginHandle<R>);

#[derive(Serialize)]
struct NoArgs {}

#[derive(Serialize)]
struct SaveArgs<'a> {
    token: &'a str,
}

#[derive(Deserialize)]
struct StoredToken {
    #[serde(default)]
    token: Option<String>,
}

#[derive(Deserialize)]
struct Done {}

/// Registra el plugin Kotlin que cifra el token con una clave del Android Keystore.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("secure-session")
        .setup(|app, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, PLUGIN_CLASS)?;
            app.manage(Vault(handle));
            Ok(())
        })
        .build()
}

fn call<R: Runtime, T: serde::de::DeserializeOwned>(
    app: &AppHandle<R>,
    command: &str,
    payload: impl Serialize,
) -> Result<T, String> {
    let vault = app.try_state::<Vault<R>>().ok_or(UNAVAILABLE)?;
    vault
        .0
        .run_mobile_plugin(command, payload)
        .map_err(|_| UNAVAILABLE.to_owned())
}

pub fn read<R: Runtime>(app: &AppHandle<R>) -> Result<Option<String>, String> {
    call::<R, StoredToken>(app, "read", NoArgs {}).map(|stored| stored.token)
}

pub fn save<R: Runtime>(app: &AppHandle<R>, token: &str) -> Result<(), String> {
    call::<R, Done>(app, "save", SaveArgs { token }).map(|_| ())
}

pub fn clear<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    call::<R, Done>(app, "clear", NoArgs {}).map(|_| ())
}
