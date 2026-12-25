//! Desktop system tray icon and close-to-tray lifecycle (Discord-style).
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    AppHandle, Emitter, Manager, Window, WindowEvent, Wry,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

pub const TRAY_ID: &str = "main-tray";

pub struct TrayState {
    minimize_to_tray: AtomicBool,
    quitting: AtomicBool,
}

impl Default for TrayState {
    fn default() -> Self {
        Self {
            minimize_to_tray: AtomicBool::new(true),
            quitting: AtomicBool::new(false),
        }
    }
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
        }
        let _ = window.set_focus();
    }
}

pub fn cleanup(app: &AppHandle) {
    let _ = app.remove_tray_by_id(TRAY_ID);
}

pub fn quit(app: &AppHandle) {
    app.state::<TrayState>()
        .quitting
        .store(true, Ordering::SeqCst);
    cleanup(app);
    app.exit(0);
}

/// Detect whether Alt+F4 is held while the OS delivers `CloseRequested`, so
/// Alt+F4 terminates the app even when focus is on the window frame.
#[cfg(target_os = "windows")]
fn alt_f4_pressed() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F4, VK_MENU};
    // SAFETY: GetAsyncKeyState is a pure Win32 query taking virtual-key codes.
    unsafe {
        let alt = (GetAsyncKeyState(i32::from(VK_MENU)) as u16) & 0x8000 != 0;
        let f4 = (GetAsyncKeyState(i32::from(VK_F4)) as u16) & 0x8000 != 0;
        alt && f4
    }
}

#[cfg(not(target_os = "windows"))]
fn alt_f4_pressed() -> bool {
    false
}

/// The icon's menu in one of the app's two languages.
fn menu(app: &AppHandle, language: &str) -> tauri::Result<Menu<Wry>> {
    let [open, check_updates, quit] = if language == "id" {
        ["Buka MIA++", "Cek update", "Tutup MIA++"]
    } else {
        ["Open MIA++", "Check for updates", "Quit MIA++"]
    };
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("open", open)?,
            &item("check_updates", check_updates)?,
            &PredefinedMenuItem::separator(app)?,
            &item("quit", quit)?,
        ],
    )
}

pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    // The page says which language it is in as soon as it has loaded.
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu(app.handle(), "en")?)
        .tooltip("MIA++")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "check_updates" => {
                show_main(app);
                let _ = app.emit("tray-check-updates", ());
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                show_main(tray.app_handle());
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    if let WindowEvent::CloseRequested { api, .. } = event {
        if alt_f4_pressed() {
            quit(window.app_handle());
            return;
        }
        let state = window.app_handle().state::<TrayState>();
        if state.minimize_to_tray.load(Ordering::Relaxed) && !state.quitting.load(Ordering::Relaxed)
        {
            api.prevent_close();
            let _ = window.hide();
        }
    }
}

#[tauri::command]
pub fn desktop_quit(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    quit(&app);
    Ok(())
}

#[tauri::command]
pub fn desktop_set_language(
    app: AppHandle,
    window: tauri::WebviewWindow,
    language: String,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return Ok(());
    };
    menu(&app, &language)
        .and_then(|menu| tray.set_menu(Some(menu)))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn desktop_set_minimize_to_tray(
    app: AppHandle,
    window: tauri::WebviewWindow,
    enabled: bool,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    app.state::<TrayState>()
        .minimize_to_tray
        .store(enabled, Ordering::Relaxed);
    Ok(())
}
