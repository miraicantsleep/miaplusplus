//! Desktop system tray icon and close-to-tray lifecycle (Discord-style).
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    AppHandle, Emitter, Manager, WebviewWindow, Window, WindowEvent, Wry,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

pub const TRAY_ID: &str = "main-tray";

pub struct TrayState {
    minimize_to_tray: AtomicBool,
    quitting: AtomicBool,
    /// The student asked for the window, maybe before there was one.
    wanted: AtomicBool,
}

impl Default for TrayState {
    fn default() -> Self {
        Self {
            minimize_to_tray: AtomicBool::new(true),
            quitting: AtomicBool::new(false),
            wanted: AtomicBool::new(false),
        }
    }
}

/// Brings the window to the front, wherever it is: behind another one, minimised
/// or closed to the tray.
#[cfg(not(target_os = "linux"))]
fn raise(window: &WebviewWindow) {
    let _ = window.show();
    if window.is_minimized().unwrap_or(false) {
        let _ = window.unminimize();
    }
    let _ = window.set_focus();
}

/// A Linux desktop leaves a window in the background when another program was
/// used since, so this one says that it is wanted right now. tao does not.
#[cfg(target_os = "linux")]
fn raise(window: &WebviewWindow) {
    use gtk::{glib::object::Cast, prelude::*};

    let main = window.clone();
    let _ = window.run_on_main_thread(move || {
        let Ok(main) = main.gtk_window() else { return };
        // A window that was to go out of the way takes no keyboard at first.
        main.set_accept_focus(true);
        let x11 = main.window().and_then(|it| it.downcast().ok());
        if let Some(x11) = x11 {
            let now = gdkx11::functions::x11_get_server_time(&x11);
            x11.set_user_time(now);
            main.present_with_time(now);
        } else if !main.is_active() {
            // Wayland takes no such word from a program, and does not say when a
            // window is minimised. One that is shown anew does come to the front.
            main.hide();
            main.deiconify();
            main.show();
        }
    });
}

pub fn show_main(app: &AppHandle) {
    app.state::<TrayState>()
        .wanted
        .store(true, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window("main") {
        raise(&window);
    }
}

/// Not every Linux desktop shows tray icons, so there the window stays within
/// reach in the taskbar, and takes the keyboard when it is opened from it.
#[cfg(target_os = "linux")]
fn put_away(window: &WebviewWindow) {
    use gtk::{gdk::WindowState, glib::Propagation, prelude::*};

    let Ok(main) = window.gtk_window() else {
        return;
    };
    main.connect_window_state_event(|main, event| {
        if event.new_window_state().contains(WindowState::ICONIFIED) {
            main.set_accept_focus(true);
        }
        Propagation::Proceed
    });
    main.iconify();
}

/// After a start by itself the window stays out of the way, unless the student
/// asked for it with "Restart now" or while MIA++ was still starting.
pub fn wait(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    // The page is to have the keyboard once its window does. Windows sees to
    // that itself, and this would take it from the program in use there.
    #[cfg(not(target_os = "windows"))]
    {
        let page: &tauri::Webview = window.as_ref();
        let _ = page.set_focus();
    }
    let asked_for =
        crate::autostart::restarted(app) || app.state::<TrayState>().wanted.load(Ordering::Relaxed);
    if asked_for {
        raise(&window);
    }
    #[cfg(target_os = "linux")]
    if !asked_for {
        put_away(&window);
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
pub fn desktop_quit(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    quit(&app);
    Ok(())
}

#[tauri::command]
pub fn desktop_set_language(
    app: AppHandle,
    window: WebviewWindow,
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
    window: WebviewWindow,
    enabled: bool,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    app.state::<TrayState>()
        .minimize_to_tray
        .store(enabled, Ordering::Relaxed);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_visible(enabled)
            .map_err(|error| error.to_string())?;
    }
    // Without the icon nothing brings a hidden window back.
    if !enabled && !window.is_visible().unwrap_or(true) {
        show_main(&app);
    }
    Ok(())
}
