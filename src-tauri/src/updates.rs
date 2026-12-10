use crate::release_feed::{
    self, CHECK_ERROR, DOWNLOAD_TIMEOUT, MAX_RELEASES_TO_PROBE, STALL_TIMEOUT,
};
use semver::Version;
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, State, Url, WebviewWindow, ipc::Channel};
use tauri_plugin_updater::{Update, UpdaterExt};

const DOWNLOAD_ERROR: &str = "Could not download the update.";
const INSTALL_ERROR: &str = "Could not install the update.";

#[derive(Default)]
pub struct UpdateState {
    checking: tokio::sync::Mutex<()>,
    ready: Mutex<Option<PreparedUpdate>>,
}

struct PreparedUpdate {
    update: Update,
    bytes: Vec<u8>,
}

enum ReleaseCheck {
    Found(Box<Update>),
    /// Tag has no published `latest.json`, or has no build for this platform.
    Unavailable,
    /// Network error, non-404 status, or manifest mismatch.
    Failed,
}

fn is_missing_target(err: &tauri_plugin_updater::Error) -> bool {
    matches!(
        err,
        tauri_plugin_updater::Error::TargetNotFound(_)
            | tauri_plugin_updater::Error::TargetsNotFound(_)
    )
}

async fn check_release(
    app: &AppHandle,
    client: &reqwest::Client,
    version: &Version,
    tag: &str,
) -> ReleaseCheck {
    let release_root = release_feed::release_root(tag);
    let Ok(manifest) = Url::parse(&format!("{release_root}latest.json")) else {
        return ReleaseCheck::Failed;
    };
    match client.head(manifest.clone()).send().await {
        Ok(response) if response.status() == reqwest::StatusCode::NOT_FOUND => {
            return ReleaseCheck::Unavailable;
        }
        Ok(response) if !response.status().is_success() => return ReleaseCheck::Failed,
        Err(_) => return ReleaseCheck::Failed,
        Ok(_) => {}
    }
    let Ok(builder) = app.updater_builder().endpoints(vec![manifest]) else {
        return ReleaseCheck::Failed;
    };
    // The timeout covers this check only; the client setup is used again for
    // the download, which is where a stall matters.
    let Ok(updater) = builder
        .timeout(Duration::from_secs(20))
        .configure_client(|client| client.read_timeout(STALL_TIMEOUT))
        .build()
    else {
        return ReleaseCheck::Failed;
    };
    match updater.check().await {
        Ok(Some(update))
            if update.version == version.to_string()
                && update.download_url.as_str().starts_with(&release_root) =>
        {
            ReleaseCheck::Found(Box::new(update))
        }
        Ok(None) => ReleaseCheck::Unavailable,
        Err(ref err) if is_missing_target(err) => ReleaseCheck::Unavailable,
        Ok(Some(_)) | Err(_) => ReleaseCheck::Failed,
    }
}

/// The NSIS install can replace its own executable; a portable copy cannot.
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn installed_at(executable: &std::path::Path) -> bool {
    executable
        .parent()
        .is_some_and(|directory| directory.join("uninstall.exe").is_file())
}

/// An app bundle at `<name>.app/Contents/MacOS/<bin>` can replace itself
/// unless it is running out of a mounted disk image or App Translocation.
#[cfg(target_os = "macos")]
pub fn installed_at(executable: &std::path::Path) -> bool {
    let Some(macos_dir) = executable.parent() else {
        return false;
    };
    let Some(contents_dir) = macos_dir.parent() else {
        return false;
    };
    let Some(bundle_dir) = contents_dir.parent() else {
        return false;
    };
    macos_dir.file_name().is_some_and(|name| name == "MacOS")
        && contents_dir
            .file_name()
            .is_some_and(|name| name == "Contents")
        && bundle_dir
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        && !bundle_dir.starts_with("/Volumes")
        && !bundle_dir
            .components()
            .any(|component| component.as_os_str() == "AppTranslocation")
}

pub fn configured(config: &tauri::utils::config::Config) -> bool {
    config
        .plugins
        .0
        .get("updater")
        .and_then(|plugin| plugin.get("pubkey"))
        .and_then(serde_json::Value::as_str)
        .is_some_and(|key| !key.trim().is_empty())
}

/// Whether this copy can replace itself. Windows asks for the NSIS
/// uninstaller; on Linux the updater plugin rewrites the AppImage named by
/// `$APPIMAGE`, so that file is the installation; on macOS it swaps the
/// running `.app` bundle on disk.
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64"),
    target_os = "macos"
))]
fn installed() -> bool {
    std::env::current_exe().is_ok_and(|path| installed_at(&path))
}

#[cfg(target_os = "linux")]
fn installed() -> bool {
    std::env::var_os("APPIMAGE").is_some_and(|path| !path.is_empty())
}

#[cfg(not(any(
    all(target_os = "windows", target_arch = "x86_64"),
    target_os = "linux",
    target_os = "macos"
)))]
fn installed() -> bool {
    false
}

fn supported(app: &AppHandle) -> bool {
    configured(app.config()) && installed()
}

#[tauri::command]
pub fn desktop_update_supported(app: AppHandle, window: WebviewWindow) -> Result<bool, String> {
    crate::auth::authorize(&window)?;
    Ok(supported(&app))
}

#[tauri::command]
pub async fn desktop_update_check(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, UpdateState>,
    progress: Channel<()>,
) -> Result<Option<String>, String> {
    crate::auth::authorize(&window)?;
    if !supported(&app) {
        return Ok(None);
    }
    let _checking = state.checking.lock().await;
    if let Some(ready) = state.ready.lock().map_err(|_| CHECK_ERROR)?.as_ref() {
        return Ok(Some(ready.update.version.clone()));
    }
    let current = &app.package_info().version;
    let client = release_feed::client()?;
    let releases = release_feed::fetch_newer(&client, current).await?;
    if releases.is_empty() {
        return Ok(None);
    }
    // Skip unpublished draft tags or releases without a build for this
    // platform rather than failing the check on platform-only hotfixes.
    let mut found = None;
    let mut had_failure = false;
    for (version, tag) in releases.iter().take(MAX_RELEASES_TO_PROBE) {
        match check_release(&app, &client, version, tag).await {
            ReleaseCheck::Found(update) => {
                found = Some(*update);
                break;
            }
            ReleaseCheck::Unavailable => continue,
            ReleaseCheck::Failed => had_failure = true,
        }
    }
    let Some(mut update) = found else {
        return if had_failure {
            Err(CHECK_ERROR.into())
        } else {
            Ok(None)
        };
    };
    let _ = progress.send(());
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|_| DOWNLOAD_ERROR)?;
    let version = update.version.clone();
    *state.ready.lock().map_err(|_| DOWNLOAD_ERROR)? = Some(PreparedUpdate { update, bytes });
    Ok(Some(version))
}

/// Installs the downloaded update, once. A failed install keeps it, so the
/// user can try again without another download, but not while the app is
/// quitting: on macOS one quit can get here twice, and the second try would
/// ask for the admin password again.
fn install_ready<T>(
    ready: &mut Option<T>,
    quitting: bool,
    install: impl FnOnce(&T) -> tauri_plugin_updater::Result<()>,
) -> Result<(), String> {
    let result = install(ready.as_ref().ok_or(INSTALL_ERROR)?);
    if result.is_ok() || quitting {
        *ready = None;
    }
    result.map_err(|_| INSTALL_ERROR.into())
}

fn install(state: &UpdateState, restart: bool) -> Result<(), String> {
    let mut ready = state.ready.lock().map_err(|_| INSTALL_ERROR)?;
    install_ready(&mut ready, !restart, |prepared| {
        prepared
            .update
            .clone()
            .restart_after_install(restart)
            .install(&prepared.bytes)
    })
}

pub fn install_on_exit(app: &AppHandle) {
    if supported(app) {
        // Ignore an incomplete download or launch failure and let the app exit.
        let _ = install(&app.state::<UpdateState>(), false);
    }
}

#[tauri::command]
pub fn desktop_update_restart(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, UpdateState>,
) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    if !supported(&app) {
        return Err(INSTALL_ERROR.into());
    }
    crate::autostart::restarting(&app);
    install(&state, true)?;
    // Windows NSIS relaunches the app itself; on Linux AppImage and macOS
    // `install()` only replaces the bundle on disk.
    #[cfg(not(target_os = "windows"))]
    app.request_restart();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_target_errors_are_treated_as_unavailable() {
        assert!(is_missing_target(
            &tauri_plugin_updater::Error::TargetNotFound("windows-x86_64-nsis".into())
        ));
        assert!(is_missing_target(
            &tauri_plugin_updater::Error::TargetsNotFound(vec![
                "windows-x86_64-nsis".into(),
                "windows-x86_64".into()
            ])
        ));
        assert!(!is_missing_target(
            &tauri_plugin_updater::Error::EmptyEndpoints
        ));
    }

    #[test]
    fn a_slow_but_steady_download_has_time_to_finish() {
        // The Linux AppImage, the largest update, at 0.5 Mbit/s.
        let seconds = 86_071_800 * 8 / 500_000;
        assert!(DOWNLOAD_TIMEOUT.as_secs() > seconds);
    }

    #[test]
    fn a_failed_install_is_kept_for_another_try_unless_the_app_is_quitting() {
        let fails = |_: &&str| Err(tauri_plugin_updater::Error::EmptyEndpoints);
        let mut ready = Some("update");
        assert!(install_ready(&mut ready, false, fails).is_err());
        assert_eq!(ready, Some("update"));
        assert!(install_ready(&mut ready, true, fails).is_err());
        assert_eq!(ready, None);
    }

    #[test]
    fn an_update_installs_only_once() {
        let mut ready = Some("update");
        assert!(install_ready(&mut ready, false, |_| Ok(())).is_ok());
        assert!(install_ready(&mut ready, true, |_| panic!("installed twice")).is_err());
    }

    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    #[test]
    fn installed_executable_has_the_nsis_uninstaller() {
        let directory = tempfile::tempdir().unwrap();
        let executable = directory.path().join("miaplusplus.exe");
        assert!(!installed_at(&executable));
        std::fs::write(directory.path().join("uninstall.exe"), []).unwrap();
        assert!(installed_at(&executable));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn installed_bundle_is_an_app_outside_volumes_and_translocation() {
        use std::path::Path;

        assert!(installed_at(Path::new(
            "/Applications/MIA++.app/Contents/MacOS/miaplusplus"
        )));
        assert!(installed_at(Path::new(
            "/Users/student/Applications/MIA++.app/Contents/MacOS/miaplusplus"
        )));
        assert!(!installed_at(Path::new(
            "/Volumes/MIA++/MIA++.app/Contents/MacOS/miaplusplus"
        )));
        assert!(!installed_at(Path::new(
            "/private/var/folders/aa/bb/T/AppTranslocation/1234/d/MIA++.app/Contents/MacOS/miaplusplus"
        )));
        assert!(!installed_at(Path::new(
            "/Users/student/miaplusplus/src-tauri/target/debug/miaplusplus"
        )));
    }
}
