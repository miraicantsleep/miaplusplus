//! The app has a theme of its own, and Android draws the icons in the system
//! bars. AppearancePlugin.kt gives them the colour that shows on it.

use serde::Serialize;
use tauri::{Manager, State, WebviewWindow, Wry, plugin::PluginHandle};

pub struct Appearance(PluginHandle<Wry>);

pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
    tauri::plugin::Builder::new("appearance")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("com.mirai.miaplusplus", "AppearancePlugin")?;
            app.manage(Appearance(handle));
            Ok(())
        })
        .build()
}

#[derive(Serialize)]
struct SetDarkArgs {
    dark: bool,
    chosen: bool,
}

/// Tells Android which theme the page has, and whether it was picked in the
/// app or is the phone's own.
#[tauri::command]
pub fn android_set_dark(
    window: WebviewWindow,
    appearance: State<'_, Appearance>,
    dark: bool,
    chosen: bool,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    appearance
        .0
        .run_mobile_plugin::<()>("setDark", SetDarkArgs { dark, chosen })
        .map_err(|error| error.to_string())
}
