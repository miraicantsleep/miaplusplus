//! Classroom files on Android: Tauri's download folder there is private to
//! the app (Android/data/…), which the Files app does not show. A file is
//! downloaded into the app cache as on desktop, then handed to
//! DownloadsPlugin.kt, which puts it in the phone's Downloads.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State, WebviewWindow, Wry, plugin::PluginHandle};

pub struct Downloads(PluginHandle<Wry>);

pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
    tauri::plugin::Builder::new("downloads")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.mirai.miaplusplus", "DownloadsPlugin")?;
            app.manage(Downloads(handle));
            Ok(())
        })
        .build()
}

/// Where a download waits before it moves to Downloads.
pub fn staging(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_cache_dir()
        .map(|cache| cache.join("downloads"))
        .map_err(|_| "Could not locate your Downloads folder.".into())
}

#[derive(Serialize)]
struct SaveArgs {
    path: String,
    name: String,
}

#[derive(Deserialize)]
struct Saved {
    uri: String,
    name: String,
}

/// Moves a staged download into Downloads. Returns the content URI that
/// [`android_open_download`] opens and the name Android gave the file.
pub fn publish(app: &AppHandle, path: String, name: String) -> Result<(String, String), String> {
    let downloads = app.state::<Downloads>();
    let result = downloads.0.run_mobile_plugin::<Saved>(
        "save",
        SaveArgs {
            path: path.clone(),
            name,
        },
    );
    let _ = std::fs::remove_file(&path);
    let saved = result.map_err(|error| match error {
        tauri::plugin::mobile::PluginInvokeError::InvokeRejected(rejected) => rejected
            .message
            .unwrap_or_else(|| "Could not save the file to Downloads.".into()),
        _ => "Could not save the file to Downloads.".into(),
    })?;
    Ok((saved.uri, saved.name))
}

#[derive(Serialize)]
struct OpenArgs {
    uri: String,
}

/// Opens a file saved by [`publish`] in the app the user picks.
#[tauri::command]
pub fn android_open_download(
    window: WebviewWindow,
    downloads: State<'_, Downloads>,
    uri: String,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    downloads
        .0
        .run_mobile_plugin::<()>("open", OpenArgs { uri })
        .map_err(|error| match error {
            tauri::plugin::mobile::PluginInvokeError::InvokeRejected(rejected) => rejected
                .message
                .unwrap_or_else(|| "This file cannot be opened.".into()),
            _ => "This file cannot be opened.".into(),
        })
}
