//! The phone's own calendar. The page plans what belongs in it
//! (src/lib/workspace/calendar), and PhoneCalendar.kt brings the calendar the
//! student chose in line, changing only events MIA++ added.

use serde::{Deserialize, Serialize};
use tauri::{State, WebviewWindow, Wry, plugin::PluginHandle};

/// A semester's classes and deadlines are some hundred kilobytes at most.
const MAX_PLAN: usize = 2 * 1024 * 1024;
const FAILED: &str = "Could not change your calendar. Try again.";

pub struct Calendar(PluginHandle<Wry>);

pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
    tauri::plugin::Builder::new("phone-calendar")
        .setup(|app, api| {
            use tauri::Manager;
            let handle = api.register_android_plugin("com.mirai.miaplusplus", "CalendarPlugin")?;
            app.manage(Calendar(handle));
            Ok(())
        })
        .build()
}

#[derive(Serialize)]
struct Empty {}

#[derive(Deserialize, Serialize)]
pub struct PhoneCalendar {
    id: String,
    name: String,
    account: String,
}

#[derive(Deserialize)]
struct Listed {
    calendars: Option<Vec<PhoneCalendar>>,
}

/// The calendars MIA++ may write to, after asking for access if needed; `None`
/// when the student does not allow it. Async, as the question may wait.
#[tauri::command]
pub async fn android_calendar_list(
    window: WebviewWindow,
    calendar: State<'_, Calendar>,
) -> Result<Option<Vec<PhoneCalendar>>, String> {
    crate::auth::authorize(&window)?;
    calendar
        .0
        .run_mobile_plugin_async::<Listed>("list", Empty {})
        .await
        .map(|listed| listed.calendars)
        .map_err(|_| "Could not read your calendars. Try again.".into())
}

#[derive(Serialize)]
struct SyncArgs {
    calendar: String,
    plan: String,
}

#[derive(Deserialize)]
struct Synced {
    state: String,
}

/// Brings the calendar in line with the plan: "ok", "denied" when access was
/// taken away, or "gone" when the calendar is.
#[tauri::command]
pub async fn android_calendar_sync(
    window: WebviewWindow,
    state: State<'_, Calendar>,
    calendar: String,
    plan: serde_json::Value,
) -> Result<String, String> {
    crate::auth::authorize(&window)?;
    let plan = plan.to_string();
    if plan.len() > MAX_PLAN {
        return Err(FAILED.into());
    }
    state
        .0
        .run_mobile_plugin_async::<Synced>("sync", SyncArgs { calendar, plan })
        .await
        .map(|synced| synced.state)
        .map_err(|_| FAILED.into())
}

/// Takes every event MIA++ added out of the calendar.
#[tauri::command]
pub async fn android_calendar_clear(
    window: WebviewWindow,
    calendar: State<'_, Calendar>,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    calendar
        .0
        .run_mobile_plugin_async::<serde::de::IgnoredAny>("clear", Empty {})
        .await
        .map(|_| ())
        .map_err(|_| FAILED.into())
}
