#[cfg(target_os = "android")]
mod android_appearance;
#[cfg(target_os = "android")]
mod android_background;
#[cfg(target_os = "android")]
mod android_calendar;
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
    #[cfg_attr(mobile, expect(unused_mut))]
    let mut context = tauri::generate_context!();
    #[cfg(desktop)]
    let by_itself = autostart::by_itself(std::env::args_os());
    // First of all, because a copy that is running already ends this start: the
    // one opened last is the one to start next time.
    #[cfg(desktop)]
    autostart::refresh();
    // Such a start must not get in the way of what the student is doing. On
    // Linux the window still shows for a moment, without taking the keyboard:
    // only one that was there can wait in the taskbar.
    #[cfg(desktop)]
    if by_itself {
        for window in &mut context.config_mut().app.windows {
            window.focus = false;
            window.visible = cfg!(target_os = "linux");
        }
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(!by_itself);
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _| {
        if !autostart::by_itself(args) {
            tray::show_main(app);
        }
    }));
    #[cfg(desktop)]
    let builder = {
        let builder = builder
            .manage(tray::TrayState::default())
            .manage(updates::UpdateState::default())
            .setup(move |app| {
                tray::setup(app)?;
                if by_itself {
                    tray::wait(app.handle());
                }
                #[cfg(target_os = "macos")]
                autostart::only_the_entry_opens_it();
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
        .plugin(android_calendar::init())
        .plugin(android_appearance::init())
        .manage(android_update::UpdateState::default());
    // Check-in reads the device's position. WebView2 asks Windows itself, and
    // on Android LocationPlugin.kt asks for the permission before the page does;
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
            auth::auth_check_again,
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
            tray::desktop_set_language,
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
            #[cfg(target_os = "android")]
            android_calendar::android_calendar_list,
            #[cfg(target_os = "android")]
            android_calendar::android_calendar_sync,
            #[cfg(target_os = "android")]
            android_calendar::android_calendar_clear,
            #[cfg(target_os = "android")]
            android_appearance::android_set_dark,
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
                // On macOS, Cmd+Q, the Dock, the app menu and logging out quit
                // without the exit request above, so a downloaded update
                // installs here instead.
                #[cfg(target_os = "macos")]
                updates::install_on_exit(_app);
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

#[cfg(test)]
mod tests {
    #[test]
    fn packages_say_the_app_is_independent_and_keep_their_publisher() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let bundle = &config["bundle"];
        let text = |key: &str| bundle[key].as_str().unwrap_or_default();
        assert!(text("shortDescription").starts_with("Unofficial"));
        assert!(
            text("longDescription")
                .contains("independent student project, not an official ITS product")
        );
        // The Windows installer finds an installed copy under its publisher.
        assert!(bundle.get("publisher").is_none());
    }
}
