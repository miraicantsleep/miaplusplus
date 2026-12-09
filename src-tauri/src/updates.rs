use semver::Version;
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, State, Url, WebviewWindow, ipc::Channel};
use tauri_plugin_updater::{Update, UpdaterExt};

// The public Atom feed avoids GitHub's 60 req/hr REST API limit on shared
// campus IPs. It also lists bare git tags and unpublished drafts, so each
// candidate tag's `latest.json` is probed and 404s are skipped as unpublished.
const RELEASE_FEED: &str = "https://github.com/miraicantsleep/miaplusplus/releases.atom";
const RELEASE_TAG: &str = "https://github.com/miraicantsleep/miaplusplus/releases/tag/";
const RELEASE_DOWNLOAD: &str = "https://github.com/miraicantsleep/miaplusplus/releases/download/";
const CHECK_ERROR: &str = "Could not check for updates.";
const DOWNLOAD_ERROR: &str = "Could not download the update.";
const INSTALL_ERROR: &str = "Could not install the update.";
/// Probe enough recent tags to skip several consecutive platform-only releases.
const MAX_RELEASES_TO_PROBE: usize = 10;
const MAX_FEED_BYTES: usize = 512 * 1024;

#[derive(Default)]
pub struct UpdateState {
    checking: tokio::sync::Mutex<()>,
    ready: Mutex<Option<PreparedUpdate>>,
}

struct PreparedUpdate {
    update: Update,
    bytes: Vec<u8>,
}

/// Release tags in the feed, newer than `current` and on its channel
/// (pre-release builds take pre-releases; stable builds only stable), newest first.
fn newer_releases(feed: &str, current: &Version) -> Vec<(Version, String)> {
    let mut releases: Vec<(Version, String)> = feed
        .split(RELEASE_TAG)
        .skip(1)
        .filter_map(|rest| {
            let tag = &rest[..rest.find('"')?];
            let version = Version::parse(tag.strip_prefix('v')?).ok()?;
            let allowed = version.cmp_precedence(current).is_gt()
                && (version.pre.is_empty() || !current.pre.is_empty());
            allowed.then(|| (version, tag.to_owned()))
        })
        .collect();
    releases.sort_by(|(left, _), (right, _)| right.cmp_precedence(left));
    releases.dedup_by(|a, b| a.1 == b.1);
    releases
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
    // SemVer tags can contain '+' in their build metadata, which GitHub encodes.
    let release_root = format!("{RELEASE_DOWNLOAD}{}/", tag.replace('+', "%2B"));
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
    let Ok(updater) = builder.timeout(Duration::from_secs(20)).build() else {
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
fn installed_at(executable: &std::path::Path) -> bool {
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
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("MIA++/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| CHECK_ERROR)?;
    let mut feed_response = client
        .get(RELEASE_FEED)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| CHECK_ERROR)?;
    if feed_response
        .content_length()
        .is_some_and(|len| len > MAX_FEED_BYTES as u64)
    {
        return Err(CHECK_ERROR.into());
    }
    let mut feed_bytes = Vec::new();
    while let Some(chunk) = feed_response.chunk().await.map_err(|_| CHECK_ERROR)? {
        if feed_bytes.len().saturating_add(chunk.len()) > MAX_FEED_BYTES {
            return Err(CHECK_ERROR.into());
        }
        feed_bytes.extend_from_slice(&chunk);
    }
    let feed = String::from_utf8(feed_bytes).map_err(|_| CHECK_ERROR)?;
    let releases = newer_releases(&feed, current);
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
    update.timeout = Some(Duration::from_secs(300));
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|_| DOWNLOAD_ERROR)?;
    let version = update.version.clone();
    *state.ready.lock().map_err(|_| DOWNLOAD_ERROR)? = Some(PreparedUpdate { update, bytes });
    Ok(Some(version))
}

fn install(state: &UpdateState, restart: bool) -> Result<(), String> {
    let mut ready = state.ready.lock().map_err(|_| INSTALL_ERROR)?;
    let prepared = ready.as_ref().ok_or(INSTALL_ERROR)?;
    // Take the prepared update only once. Reuse the validated download after a
    // launch failure, without running the installer twice from competing events.
    prepared
        .update
        .clone()
        .restart_after_install(restart)
        .install(&prepared.bytes)
        .map_err(|_| INSTALL_ERROR)?;
    *ready = None;
    Ok(())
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

    fn feed(tags: &[&str]) -> String {
        tags.iter()
            .map(|tag| {
                format!("<link rel=\"alternate\" type=\"text/html\" href=\"{RELEASE_TAG}{tag}\"/>")
            })
            .collect()
    }

    fn tags(feed: &str, current: &str) -> Vec<String> {
        newer_releases(feed, &Version::parse(current).unwrap())
            .into_iter()
            .map(|(_, tag)| tag)
            .collect()
    }

    #[test]
    fn lists_newer_releases_on_the_current_channel_newest_first() {
        let feed = feed(&[
            "v0.1.0-alpha.9",
            "v0.1.0-alpha.10",
            "v0.0.9",
            "vbackup",
            "v0.2.0",
        ]);
        assert_eq!(
            tags(&feed, "0.1.0-alpha.8"),
            ["v0.2.0", "v0.1.0-alpha.10", "v0.1.0-alpha.9"]
        );
        assert_eq!(tags(&feed, "0.0.8"), ["v0.2.0", "v0.0.9"]);
        assert!(tags(&feed, "0.2.0").is_empty());
    }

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
