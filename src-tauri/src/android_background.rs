//! The background check on Android. BackgroundSync.kt schedules it with
//! WorkManager about every six hours, while the phone is online and its
//! battery is not low, and calls [`Java_com_mirai_miaplusplus_BackgroundSync_run`]
//! to do the work (src/auth/background.rs). The app hands it a config through
//! [`android_background_configure`] and takes back what it did through
//! [`android_background_take`].

use jni::JNIEnv;
use jni::objects::{JClass, JObject, JString};
use jni::sys::jstring;
use serde::{Deserialize, Serialize};
use tauri::{State, WebviewWindow, Wry, plugin::PluginHandle};

/// A config is a few kilobytes; anything near this is not one.
const MAX_CONFIG: usize = 256 * 1024;
const FAILED: &str = r#"{"status":"failed"}"#;

pub struct Background(PluginHandle<Wry>);

pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
    tauri::plugin::Builder::new("background")
        .setup(|app, api| {
            use tauri::Manager;
            let handle =
                api.register_android_plugin("com.mirai.miaplusplus", "BackgroundPlugin")?;
            app.manage(Background(handle));
            Ok(())
        })
        .build()
}

#[derive(Serialize)]
struct ConfigureArgs {
    config: Option<String>,
    enabled: bool,
}

/// Saves what the background check needs and turns it on or off. No config
/// (signed out) turns it off and forgets what it saved.
#[tauri::command]
pub fn android_background_configure(
    window: WebviewWindow,
    background: State<'_, Background>,
    config: Option<serde_json::Value>,
    enabled: bool,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    let config = match config {
        Some(config) => {
            serde_json::from_value::<crate::auth::background::Config>(config.clone())
                .map_err(|_| "The background check settings are not valid.")?;
            let text = config.to_string();
            if text.len() > MAX_CONFIG {
                return Err("The background check settings are too large.".into());
            }
            Some(text)
        }
        None => None,
    };
    background
        .0
        .run_mobile_plugin::<()>(
            "configure",
            ConfigureArgs {
                enabled: enabled && config.is_some(),
                config,
            },
        )
        .map_err(|_| "Could not set up the background check.".into())
}

#[derive(Serialize)]
struct Empty {}

#[derive(Deserialize)]
struct Taken {
    results: Option<String>,
}

/// What background checks did since the app last asked: the reminders they
/// armed and the materials they announced, so the app does not repeat them.
#[tauri::command]
pub fn android_background_take(
    window: WebviewWindow,
    background: State<'_, Background>,
) -> Result<Option<serde_json::Value>, String> {
    crate::auth::authorize(&window)?;
    let taken = background
        .0
        .run_mobile_plugin::<Taken>("take", Empty {})
        .map_err(|_| "Could not read the background check.")?;
    Ok(taken
        .results
        .and_then(|results| serde_json::from_str(&results).ok()))
}

/// `BackgroundSync.run(context, config)`: one background check, reported as
/// JSON. Runs on WorkManager's thread and blocks until done.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_mirai_miaplusplus_BackgroundSync_run<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    context: JObject<'local>,
    config: JString<'local>,
) -> jstring {
    let report = env
        .get_string(&config)
        .ok()
        .map(String::from)
        .filter(|config| config.len() <= MAX_CONFIG)
        .and_then(|config| {
            crate::auth::open_android_store(&mut env, &context).ok()?;
            Some(crate::auth::background::run(&config))
        })
        .unwrap_or_else(|| FAILED.into());
    env.new_string(report)
        .map(JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}
