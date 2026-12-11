use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime};

const PLUGIN_PACKAGE: &str = "com.minicajero.app";
const PLUGIN_CLASS: &str = "PrintSharePlugin";

struct Native<R: Runtime>(PluginHandle<R>);

#[derive(Serialize)]
struct PrintArgs<'a> {
    title: &'a str,
}

#[derive(Serialize)]
struct ShareArgs<'a> {
    text: &'a str,
}

#[derive(Deserialize)]
struct Done {}

/// Registra el plugin Kotlin que usa `PrintManager` y la hoja de compartir de Android.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("print-share")
        .setup(|app, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, PLUGIN_CLASS)?;
            app.manage(Native(handle));
            Ok(())
        })
        .build()
}

fn call<R: Runtime>(app: &AppHandle<R>, command: &str, payload: impl Serialize, failure: &str) -> Result<(), String> {
    let native = app.try_state::<Native<R>>().ok_or(failure)?;
    native
        .0
        .run_mobile_plugin::<Done>(command, payload)
        .map(|_| ())
        .map_err(|_| failure.to_owned())
}

pub fn print<R: Runtime>(app: &AppHandle<R>, title: &str) -> Result<(), String> {
    call(app, "printPage", PrintArgs { title }, "No se pudo abrir la impresión")
}

pub fn share<R: Runtime>(app: &AppHandle<R>, text: &str) -> Result<(), String> {
    call(
        app,
        "shareText",
        ShareArgs { text },
        "No se pudo abrir la hoja de compartir",
    )
}
