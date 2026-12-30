//! Android self-update, the counterpart of the desktop updater in
//! `updates.rs`.
//!
//! The newest release on this build's channel that has an Android build is
//! found through the same feed and `latest.json`, its APK is downloaded and
//! checked against MIA++'s update key (as on desktop), and Android's own
//! `PackageInstaller` installs it (`ApkInstallerPlugin.kt`). Android also
//! refuses any APK not signed with the installed app's signing key. On
//! Android 12+ an app that installed its current version updates itself
//! without asking; otherwise Android shows one confirmation.

use base64::Engine;
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use std::collections::HashMap;

/// The updater key in `latest.json` for this device's architecture.
pub fn platform_key(arch: &str) -> Option<&'static str> {
    match arch {
        "aarch64" => Some("android-aarch64"),
        "arm" => Some("android-armv7"),
        "x86_64" => Some("android-x86_64"),
        _ => None,
    }
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
    platforms: HashMap<String, Entry>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub url: String,
    pub signature: String,
}

#[derive(Debug, PartialEq)]
pub enum Pick {
    Found(Entry),
    /// No Android build for this device in the release.
    Unavailable,
    /// The manifest is not what this release should publish.
    Failed,
}

/// The APK for `key` in a release's `latest.json`, if it belongs to that
/// release: the manifest's version must be the tag's, and the download must
/// come from the release's own files.
pub fn pick(manifest: &[u8], version: &Version, release_root: &str, key: &str) -> Pick {
    let Ok(manifest) = serde_json::from_slice::<Manifest>(manifest) else {
        return Pick::Failed;
    };
    if Version::parse(&manifest.version).ok().as_ref() != Some(version) {
        return Pick::Failed;
    }
    match manifest.platforms.get(key) {
        None => Pick::Unavailable,
        Some(entry) if entry.url.starts_with(release_root) => Pick::Found(entry.clone()),
        Some(_) => Pick::Failed,
    }
}

/// Whether `bytes` carry a valid signature from the update key. Both values
/// are base64, as `tauri.conf.json` and `latest.json` hold them.
#[cfg(test)]
pub fn verified(bytes: &[u8], signature: &str, pubkey: &str) -> bool {
    verified_reader(bytes, signature, pubkey)
}

/// [`verified`] for data read in pieces, such as an APK on disk, so the
/// whole file never has to sit in memory.
pub fn verified_reader(mut reader: impl std::io::Read, signature: &str, pubkey: &str) -> bool {
    let decode = |value: &str| {
        base64::engine::general_purpose::STANDARD
            .decode(value.trim())
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
    };
    let (Some(signature), Some(pubkey)) = (decode(signature), decode(pubkey)) else {
        return false;
    };
    let (Ok(signature), Ok(pubkey)) = (Signature::decode(&signature), PublicKey::decode(&pubkey))
    else {
        return false;
    };
    // Only prehashed signatures are accepted, as `verify(.., false)` would.
    let Ok(mut stream) = pubkey.verify_stream(&signature) else {
        return false;
    };
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => stream.update(&buffer[..read]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
    stream.finalize().is_ok()
}

#[cfg(target_os = "android")]
pub use device::*;

#[cfg(target_os = "android")]
mod device {
    use super::{Pick, pick, platform_key, verified_reader};
    use crate::release_feed::{self, CHECK_ERROR, MAX_RELEASES_TO_PROBE};
    use serde::Deserialize;
    use std::{
        io::{BufReader, Write},
        path::{Path, PathBuf},
        sync::Mutex,
    };
    use tauri::{
        AppHandle, Manager, Runtime, State, WebviewWindow, Wry,
        ipc::Channel,
        plugin::{PluginHandle, TauriPlugin},
    };

    const DOWNLOAD_ERROR: &str = "Could not download the update.";
    const INSTALL_ERROR: &str = "Could not install the update.";
    /// A background check found an update but the phone is on mobile data.
    const METERED: &str = "The update waits for Wi-Fi.";
    const MAX_MANIFEST_BYTES: usize = 256 * 1024;
    const MAX_APK_BYTES: usize = 256 * 1024 * 1024;

    pub struct Installer<R: Runtime>(PluginHandle<R>);

    /// Registers `ApkInstallerPlugin.kt`, which drives `PackageInstaller`.
    pub fn init<R: Runtime>() -> TauriPlugin<R> {
        tauri::plugin::Builder::new("apk-installer")
            .setup(|app, api| {
                let handle =
                    api.register_android_plugin("com.mirai.miaplusplus", "ApkInstallerPlugin")?;
                app.manage(Installer(handle));
                Ok(())
            })
            .build()
    }

    #[derive(Default)]
    pub struct UpdateState {
        checking: tokio::sync::Mutex<()>,
        ready: Mutex<Option<(String, PathBuf)>>,
    }

    fn pubkey(app: &AppHandle) -> Option<String> {
        app.config()
            .plugins
            .0
            .get("updater")
            .and_then(|plugin| plugin.get("pubkey"))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_owned)
    }

    /// A debug build is signed with a debug key, which no release can update.
    fn supported(app: &AppHandle) -> bool {
        !cfg!(debug_assertions)
            && pubkey(app).is_some()
            && platform_key(std::env::consts::ARCH).is_some()
    }

    #[tauri::command]
    pub fn android_update_supported(app: AppHandle, window: WebviewWindow) -> Result<bool, String> {
        crate::auth::authorize(&window)?;
        Ok(supported(&app))
    }

    #[derive(Deserialize)]
    struct Metered {
        metered: bool,
    }

    /// Whether the phone is on mobile data or a metered hotspot.
    fn metered(installer: &Installer<Wry>) -> bool {
        installer
            .0
            .run_mobile_plugin::<Metered>("isMetered", ())
            .is_ok_and(|answer| answer.metered)
    }

    fn file_verified(path: &Path, signature: &str, pubkey: &str) -> bool {
        std::fs::File::open(path)
            .is_ok_and(|file| verified_reader(BufReader::new(file), signature, pubkey))
    }

    /// Finds the newest update and downloads it. A `background` check on
    /// mobile data stops before the download and fails quietly; the user's
    /// own check, or the next one on Wi-Fi, downloads it.
    #[tauri::command]
    pub async fn android_update_check(
        app: AppHandle,
        window: WebviewWindow,
        state: State<'_, UpdateState>,
        installer: State<'_, Installer<Wry>>,
        progress: Channel<()>,
        background: Option<bool>,
    ) -> Result<Option<String>, String> {
        crate::auth::authorize(&window)?;
        let (Some(pubkey), Some(key), true) = (
            pubkey(&app),
            platform_key(std::env::consts::ARCH),
            supported(&app),
        ) else {
            return Ok(None);
        };
        let _checking = state.checking.lock().await;
        if let Some((version, _)) = state.ready.lock().map_err(|_| CHECK_ERROR)?.as_ref() {
            return Ok(Some(version.clone()));
        }
        let client = release_feed::client()?;
        let releases = release_feed::fetch_newer(&client, &app.package_info().version).await?;
        let mut found = None;
        let mut had_failure = false;
        for (version, tag) in releases.iter().take(MAX_RELEASES_TO_PROBE) {
            let root = release_feed::release_root(tag);
            let manifest = match client.get(format!("{root}latest.json")).send().await {
                Ok(response) if response.status() == reqwest::StatusCode::NOT_FOUND => continue,
                Ok(response) if response.status().is_success() => {
                    release_feed::read_capped(response, MAX_MANIFEST_BYTES).await
                }
                _ => None,
            };
            let Some(manifest) = manifest else {
                had_failure = true;
                continue;
            };
            match pick(&manifest, version, &root, key) {
                Pick::Found(entry) => {
                    found = Some((version.to_string(), entry));
                    break;
                }
                Pick::Unavailable => continue,
                Pick::Failed => had_failure = true,
            }
        }
        let directory = app
            .path()
            .app_cache_dir()
            .map_err(|_| DOWNLOAD_ERROR)?
            .join("updates");
        let Some((version, entry)) = found else {
            return if had_failure {
                Err(CHECK_ERROR.into())
            } else {
                // Nothing newer: an APK left from an installed update goes.
                let _ = std::fs::remove_dir_all(&directory);
                Ok(None)
            };
        };
        let path = directory.join("MIA++.apk");
        let marker = directory.join("version");
        // An APK fetched before the app restarted is used again instead of
        // being downloaded again, once it still passes the signature check.
        if std::fs::read_to_string(&marker).is_ok_and(|saved| saved == version)
            && file_verified(&path, &entry.signature, &pubkey)
        {
            *state.ready.lock().map_err(|_| DOWNLOAD_ERROR)? = Some((version.clone(), path));
            return Ok(Some(version));
        }
        if background.unwrap_or(false) && metered(&installer) {
            return Err(METERED.into());
        }
        let _ = progress.send(());
        let mut response = client
            .get(&entry.url)
            .timeout(release_feed::DOWNLOAD_TIMEOUT)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| DOWNLOAD_ERROR)?;
        if response
            .content_length()
            .is_some_and(|length| length > MAX_APK_BYTES as u64)
        {
            return Err(DOWNLOAD_ERROR.into());
        }
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).map_err(|_| DOWNLOAD_ERROR)?;
        // Streamed to disk piece by piece, then checked from the file, so the
        // APK is never held in memory whole.
        let partial = directory.join("MIA++.apk.part");
        let mut file = std::fs::File::create(&partial).map_err(|_| DOWNLOAD_ERROR)?;
        let mut written = 0usize;
        while let Some(chunk) = response.chunk().await.map_err(|_| DOWNLOAD_ERROR)? {
            written = written.saturating_add(chunk.len());
            if written > MAX_APK_BYTES {
                return Err(DOWNLOAD_ERROR.into());
            }
            file.write_all(&chunk).map_err(|_| DOWNLOAD_ERROR)?;
        }
        file.sync_all().map_err(|_| DOWNLOAD_ERROR)?;
        drop(file);
        if !file_verified(&partial, &entry.signature, &pubkey) {
            let _ = std::fs::remove_dir_all(&directory);
            return Err(DOWNLOAD_ERROR.into());
        }
        std::fs::rename(&partial, &path).map_err(|_| DOWNLOAD_ERROR)?;
        // Written last, so a cut-off download is never taken as complete.
        std::fs::write(&marker, &version).map_err(|_| DOWNLOAD_ERROR)?;
        *state.ready.lock().map_err(|_| DOWNLOAD_ERROR)? = Some((version.clone(), path));
        Ok(Some(version))
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Silent {
        silent: bool,
    }

    /// Whether Android will install the update without asking: Android 12+
    /// and MIA++ installed its current version itself.
    #[tauri::command]
    pub fn android_update_silent(
        window: WebviewWindow,
        installer: State<'_, Installer<Wry>>,
    ) -> Result<bool, String> {
        crate::auth::authorize(&window)?;
        installer
            .0
            .run_mobile_plugin::<Silent>("canUpdateSilently", ())
            .map(|answer| answer.silent)
            .map_err(|_| INSTALL_ERROR.into())
    }

    #[derive(serde::Serialize)]
    struct InstallArgs {
        path: String,
    }

    /// How an install ended that did not replace the app.
    #[derive(Deserialize, serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    pub enum Outcome {
        /// Android cleared the downloaded APK.
        Missing,
        /// The student said no to Android's question, or left it.
        Cancelled,
        Failed,
    }

    #[derive(Deserialize)]
    struct Ended {
        outcome: Outcome,
    }

    /// Hands the downloaded APK to Android's installer. The app is replaced
    /// and closed once it is installed, so this answers only when it was not.
    /// Async, as that may wait for the student, and the page must go on.
    #[tauri::command]
    pub async fn android_update_install(
        window: WebviewWindow,
        state: State<'_, UpdateState>,
        installer: State<'_, Installer<Wry>>,
    ) -> Result<Outcome, String> {
        crate::auth::authorize(&window)?;
        let path = {
            let mut ready = state.ready.lock().map_err(|_| INSTALL_ERROR)?;
            let path = ready
                .as_ref()
                .map(|(_, path)| path.clone())
                .ok_or(INSTALL_ERROR)?;
            // Android may clear the cache; the next check downloads it again.
            if !path.is_file() {
                *ready = None;
                return Ok(Outcome::Missing);
            }
            path.to_string_lossy().into_owned()
        };
        installer
            .0
            .run_mobile_plugin_async::<Ended>("install", InstallArgs { path })
            .await
            .map(|answer| answer.outcome)
            .map_err(|_| INSTALL_ERROR.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "https://github.com/miraicantsleep/miaplusplus/releases/download/v0.2.0/";

    fn manifest(version: &str, url: &str) -> Vec<u8> {
        serde_json::json!({
            "version": version,
            "notes": "",
            "pub_date": "2026-12-13T00:00:00.000Z",
            "platforms": {
                "android-aarch64": { "url": url, "signature": "sig" },
                "windows-x86_64": { "url": format!("{ROOT}MIA%2B%2B_0.2.0_x64-setup.exe"), "signature": "x" }
            }
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn maps_android_architectures_to_updater_keys() {
        assert_eq!(platform_key("aarch64"), Some("android-aarch64"));
        assert_eq!(platform_key("arm"), Some("android-armv7"));
        assert_eq!(platform_key("x86_64"), Some("android-x86_64"));
        assert_eq!(platform_key("x86"), None);
    }

    #[test]
    fn picks_this_release_apk_and_nothing_else() {
        let version = Version::parse("0.2.0").unwrap();
        let apk = format!("{ROOT}MIA%2B%2B_0.2.0_android.apk");
        assert_eq!(
            pick(&manifest("0.2.0", &apk), &version, ROOT, "android-aarch64"),
            Pick::Found(Entry {
                url: apk.clone(),
                signature: "sig".into()
            })
        );
        // A release without an Android build is skipped, not an error.
        assert_eq!(
            pick(&manifest("0.2.0", &apk), &version, ROOT, "android-armv7"),
            Pick::Unavailable
        );
        // A manifest for another version, or a download from elsewhere, is refused.
        assert_eq!(
            pick(&manifest("0.1.9", &apk), &version, ROOT, "android-aarch64"),
            Pick::Failed
        );
        assert_eq!(
            pick(
                &manifest("0.2.0", "https://example.com/MIA++.apk"),
                &version,
                ROOT,
                "android-aarch64"
            ),
            Pick::Failed
        );
        assert_eq!(
            pick(b"<html>", &version, ROOT, "android-aarch64"),
            Pick::Failed
        );
    }

    // A throwaway key made with `tauri signer generate`, and the signature
    // `tauri signer sign` gave the bytes below.
    const TEST_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDQyQTY5M0FGNTQwNTY0NkMKUldSc1pBVlVyNU9tUXBLZlJwd0hnTHdnWUNNODBnYUpGWkM5MTM1Um5laG9kMnFJaUcwd1NQdXQK";
    const TEST_SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSc1pBVlVyNU9tUXVybTBtRGk4TFN3cHN3T3ZlcG81UGdUK3h0ZmxGQVVmZVQrc0o2SkMycGF3a2lpOWVUZGlTL1ZCRGhzaS9lOU1jdEkrcm9jRGVvQzB1cHMxeG5uUHdRPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2ODMyMTI0CWZpbGU6c2FtcGxlLmFwawp5d1NucHBTL3djOTJLYWFjOXZvdDRxVFJMdkFPc0RTYjFxdzdPbDlGZzdhTHZhQ0dkckJTcm9UNGwyeDFKdFNJdmh2VXFiWjdkYi9zZk51Z3l0aXBEZz09Cg==";

    #[test]
    fn accepts_only_bytes_signed_with_the_update_key() {
        assert!(verified(b"MIA++ test apk", TEST_SIGNATURE, TEST_PUBKEY));
        assert!(!verified(b"MIA++ test apk!", TEST_SIGNATURE, TEST_PUBKEY));
        assert!(!verified(b"MIA++ test apk", "not base64", TEST_PUBKEY));
        // Read in pieces, as an APK on disk is.
        use std::io::Read;
        let pieces = (&b"MIA++ "[..]).chain(&b"test"[..]).chain(&b" apk"[..]);
        assert!(verified_reader(pieces, TEST_SIGNATURE, TEST_PUBKEY));
        let wrong = (&b"MIA++ "[..]).chain(&b"test apk!"[..]);
        assert!(!verified_reader(wrong, TEST_SIGNATURE, TEST_PUBKEY));
        // MIA++'s real update key did not make this signature.
        let real = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDk2MUZGRkM3QUI4Mzc3QUYKUldTdmQ0T3J4LzhmbGg5ZjVPZCtnelQwRkw2Y1o2UWlvcmFwbXcvbjBiQ3NRdFB1RXZYLzE5WlEK";
        assert!(!verified(b"MIA++ test apk", TEST_SIGNATURE, real));
    }
}
