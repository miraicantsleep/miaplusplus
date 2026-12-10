#[cfg(target_os = "android")]
mod android_background;
#[cfg(target_os = "android")]
mod android_downloads;
#[cfg(any(target_os = "android", test))]
mod android_update;
mod auth;
#[cfg(desktop)]
mod autostart;
mod location;
mod opener;
mod release_feed;
#[cfg(desktop)]
mod tray;
#[cfg(desktop)]
mod updates;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _| {
        if !autostart::has_background_arg(&args) {
            tray::show_main(app);
        }
    }));
    #[cfg(desktop)]
    let builder = {
        let builder = builder
            .manage(tray::TrayState::default())
            .manage(updates::UpdateState::default())
            .setup(|app| {
                tray::setup(app)?;
                Ok(())
            })
            .on_window_event(tray::handle_window_event);
        if updates::configured(context.config()) {
            builder.plugin(tauri_plugin_updater::Builder::new().build())
        } else {
            builder
        }
    };
    let app = builder
        .plugin(
            tauri::plugin::Builder::<tauri::Wry, ()>::new("main-origin-guard")
                .on_navigation(|webview, url| webview.label() != "main" || auth::local_origin(url))
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init());
    #[cfg(target_os = "android")]
    let app = app
        .plugin(android_update::init())
        .plugin(auth::android_plugin())
        .plugin(location::android::init())
        .plugin(android_downloads::init())
        .plugin(android_background::init())
        .manage(android_update::UpdateState::default());
    // Check-in reads the device's position. WebView2 asks Windows itself, and
    // on Android wry asks for the location permission declared in the manifest;
    // WebKitGTK passes the request to the app and denies it when nothing
    // answers, so on Linux the main window allows geolocation on the local app
    // origin only, and nothing else.
    #[cfg(target_os = "linux")]
    let app = app.on_permission_request(|webview, kind| match kind {
        tauri::webview::PermissionKind::Geolocation
            if webview.label() == "main"
                && webview.url().is_ok_and(|url| auth::local_origin(&url)) =>
        {
            tauri::webview::PermissionResponse::Allow
        }
        _ => tauri::webview::PermissionResponse::Default,
    });
    let app = app
        .manage(auth::AuthState::default())
        .invoke_handler(tauri::generate_handler![
            auth::auth_get_status,
            location::location_from_wifi,
            location::location_from_system,
            auth::auth_set_browser_agent,
            auth::auth_connect_apps,
            auth::auth_start_login,
            auth::auth_cancel_login,
            auth::auth_logout,
            auth::auth_forget_session,
            auth::classroom_get_timeline,
            auth::classroom_get_submissions,
            auth::classroom_get_finished,
            auth::classroom_get_announcements,
            auth::classroom_get_materials,
            auth::classroom_get_material_page,
            auth::classroom_download_material,
            auth::classroom_get_courses,
            auth::mia_get_schedule,
            auth::mia_get_progress,
            auth::mia_get_teaching_week,
            auth::mia_get_attendance,
            auth::mia_get_live_class,
            auth::mia_check_in,
            auth::mia_get_record,
            auth::skem_get_progress,
            auth::snapshot_load,
            auth::snapshot_save,
            opener::desktop_open_url,
            #[cfg(desktop)]
            autostart::desktop_autostart_get,
            #[cfg(desktop)]
            autostart::desktop_autostart_set,
            #[cfg(desktop)]
            tray::desktop_set_minimize_to_tray,
            #[cfg(desktop)]
            tray::desktop_quit,
            #[cfg(desktop)]
            updates::desktop_update_supported,
            #[cfg(desktop)]
            updates::desktop_update_check,
            #[cfg(desktop)]
            updates::desktop_update_restart,
            #[cfg(target_os = "android")]
            android_update::android_update_supported,
            #[cfg(target_os = "android")]
            android_update::android_update_check,
            #[cfg(target_os = "android")]
            android_update::android_update_silent,
            #[cfg(target_os = "android")]
            android_update::android_update_install,
            #[cfg(target_os = "android")]
            location::android::location_allowed,
            #[cfg(target_os = "android")]
            android_downloads::android_open_download,
            #[cfg(target_os = "android")]
            android_background::android_background_configure,
            #[cfg(target_os = "android")]
            android_background::android_background_take,
        ])
        .build(context)
        .expect("error while building tauri application");
    app.run(|_app, _event| {
        #[cfg(desktop)]
        match _event {
            tauri::RunEvent::ExitRequested {
                code: None | Some(0),
                ..
            } => {
                updates::install_on_exit(_app);
            }
            tauri::RunEvent::Exit => {
                tray::cleanup(_app);
            }
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => {
                tray::show_main(_app);
            }
            _ => {}
        }
    });
}
