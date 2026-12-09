//! External URL opening with clean host environment on Linux AppImages.
//!
//! AppImage's `AppRun` injects `$APPDIR`-rooted paths into `XDG_DATA_DIRS`,
//! `LD_LIBRARY_PATH`, `GIO_EXTRA_MODULES`, and related variables. On minimal
//! window managers such as i3 where `XDG_DATA_DIRS` was unset beforehand,
//! `xdg-open` then sees only `$APPDIR/usr/share`, fails to locate the user's
//! `.desktop` browser entry from `mimeapps.list`, and falls back to another
//! browser (or crashes under bundled libraries). Stripping `$APPDIR` entries
//! before launching `xdg-open` restores the host environment.

const MAX_URL_LEN: usize = 8192;

#[cfg(any(target_os = "linux", test))]
const APPIMAGE_ONLY_VARS: &[&str] = &[
    "APPIMAGE",
    "APPDIR",
    "OWD",
    "ARGV0",
    "APPIMAGE_EXTRACT_AND_RUN",
];

#[cfg(any(target_os = "linux", test))]
const PATH_LIST_VARS: &[&str] = &[
    "LD_LIBRARY_PATH",
    "LD_PRELOAD",
    "PATH",
    "XDG_DATA_DIRS",
    "XDG_CONFIG_DIRS",
    "GIO_EXTRA_MODULES",
    "GSETTINGS_SCHEMA_DIR",
    "GTK_PATH",
    "GTK_IM_MODULE_FILE",
    "QT_PLUGIN_PATH",
    "GDK_PIXBUF_MODULE_FILE",
    "GDK_PIXBUF_MODULEDIR",
    "GST_PLUGIN_PATH",
    "GST_PLUGIN_SYSTEM_PATH",
    "GST_PLUGIN_SCANNER",
    "PERLLIB",
    "PYTHONPATH",
    "GI_TYPELIB_PATH",
];

#[cfg(any(target_os = "linux", test))]
#[derive(Debug, PartialEq, Eq)]
enum EnvPatch {
    Remove(String),
    Set(String, String),
}

fn validate_external_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_URL_LEN
        || trimmed.bytes().any(|b| b <= 0x20 || b == 0x7f)
    {
        return Err("Invalid URL".into());
    }
    let parsed = tauri::Url::parse(trimmed).map_err(|_| "Invalid URL".to_string())?;
    match parsed.scheme() {
        "http" | "https" if parsed.has_host() => Ok(parsed.into()),
        "mailto" | "tel" if !parsed.path().is_empty() => Ok(parsed.into()),
        _ => Err("Unsupported URL scheme".into()),
    }
}

#[cfg(any(target_os = "linux", test))]
fn is_inside_appdir(value: &str, appdir: &str) -> bool {
    value == appdir
        || value
            .strip_prefix(appdir)
            .is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(any(target_os = "linux", test))]
fn appimage_env_patches(vars: &[(String, String)]) -> Vec<EnvPatch> {
    let Some((_, raw_appdir)) = vars
        .iter()
        .find(|(k, v)| k == "APPDIR" && !v.trim().is_empty())
    else {
        return Vec::new();
    };
    let appdir = raw_appdir.trim_end_matches('/');
    if appdir.is_empty() || !appdir.starts_with('/') {
        return Vec::new();
    }

    let mut patches = Vec::new();
    for (key, value) in vars {
        if APPIMAGE_ONLY_VARS.contains(&key.as_str()) {
            patches.push(EnvPatch::Remove(key.clone()));
            continue;
        }
        if PATH_LIST_VARS.contains(&key.as_str()) {
            let parts: Vec<&str> = value
                .split(':')
                .filter(|entry| !entry.is_empty() && !is_inside_appdir(entry, appdir))
                .collect();
            let cleaned = parts.join(":");
            if cleaned.is_empty() {
                patches.push(EnvPatch::Remove(key.clone()));
            } else if cleaned != *value {
                patches.push(EnvPatch::Set(key.clone(), cleaned));
            }
            continue;
        }
        if is_inside_appdir(value, appdir) {
            patches.push(EnvPatch::Remove(key.clone()));
        }
    }
    patches
}

#[cfg(target_os = "linux")]
fn open_url_linux(url: &str) -> Result<(), String> {
    use std::io::ErrorKind;
    use std::process::{Command, Stdio};

    const LAUNCHERS: &[(&str, &[&str])] = &[
        ("xdg-open", &[]),
        ("gio", &["open"]),
        ("gnome-open", &[]),
        ("kde-open6", &["--"]),
        ("kde-open5", &["--"]),
        ("kde-open", &["--"]),
    ];

    let vars: Vec<(String, String)> = std::env::vars().collect();
    let patches = appimage_env_patches(&vars);
    let mut last_error = None;

    for (program, args) in LAUNCHERS {
        let mut cmd = Command::new(program);
        cmd.args(*args)
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for patch in &patches {
            match patch {
                EnvPatch::Remove(key) => {
                    cmd.env_remove(key);
                }
                EnvPatch::Set(key, value) => {
                    cmd.env(key, value);
                }
            }
        }
        match cmd.spawn() {
            Ok(mut child) => {
                // Reap the launcher so short-lived openers do not linger as zombies.
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {
                last_error = Some(err.to_string());
                continue;
            }
            Err(err) => {
                last_error = Some(err.to_string());
            }
        }
    }

    Err(last_error.unwrap_or_else(|| "No URL opener found".into()))
}

#[tauri::command]
pub fn desktop_open_url(window: tauri::WebviewWindow, url: String) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    let url = validate_external_url(&url)?;
    #[cfg(target_os = "linux")]
    {
        open_url_linux(&url)
    }
    #[cfg(not(target_os = "linux"))]
    {
        tauri_plugin_opener::open_url(&url, None::<&str>).map_err(|err| err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_standard_external_schemes_only() {
        assert_eq!(
            validate_external_url("https://my.its.ac.id/").as_deref(),
            Ok("https://my.its.ac.id/")
        );
        assert_eq!(
            validate_external_url("HTTP://example.com").as_deref(),
            Ok("http://example.com/")
        );
        assert_eq!(
            validate_external_url("mailto:test@its.ac.id").as_deref(),
            Ok("mailto:test@its.ac.id")
        );
        assert_eq!(
            validate_external_url("tel:+62315994251").as_deref(),
            Ok("tel:+62315994251")
        );

        assert!(validate_external_url("").is_err());
        assert!(validate_external_url("https://").is_err());
        assert!(validate_external_url("https://example.com/a b").is_err());
        assert!(validate_external_url("mailto:").is_err());
        assert!(validate_external_url("file:///etc/passwd").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("--help").is_err());
        assert!(validate_external_url("https://example.com/\nfoo").is_err());
        assert!(
            validate_external_url(&format!("https://example.com/{}", "a".repeat(9000))).is_err()
        );
    }

    #[test]
    fn leaves_non_appimage_or_relative_appdir_environment_untouched() {
        let vars = vec![
            ("XDG_DATA_DIRS".into(), "/usr/local/share:/usr/share".into()),
            ("LD_LIBRARY_PATH".into(), "/opt/custom/lib".into()),
        ];
        assert!(appimage_env_patches(&vars).is_empty());

        let relative = vec![
            ("APPDIR".into(), "relative/path".into()),
            ("PATH".into(), "relative/path/bin:/usr/bin".into()),
        ];
        assert!(appimage_env_patches(&relative).is_empty());
    }

    #[test]
    fn removes_xdg_data_dirs_when_appimage_was_only_entry() {
        let vars = vec![
            ("APPDIR".into(), "/tmp/.mount_MIAabc".into()),
            ("APPIMAGE".into(), "/home/user/MIA++.AppImage".into()),
            (
                "XDG_DATA_DIRS".into(),
                "/tmp/.mount_MIAabc/usr/share:".into(),
            ),
            (
                "LD_LIBRARY_PATH".into(),
                "/tmp/.mount_MIAabc/usr/lib:/tmp/.mount_MIAabc/usr/lib/x86_64-linux-gnu".into(),
            ),
            (
                "PATH".into(),
                "/tmp/.mount_MIAabc/usr/bin:/usr/local/bin:/usr/bin".into(),
            ),
            (
                "GIO_EXTRA_MODULES".into(),
                "/tmp/.mount_MIAabc/usr/lib/gio/modules".into(),
            ),
            ("GTK_DATA_PREFIX".into(), "/tmp/.mount_MIAabc/usr".into()),
            ("BROWSER".into(), "firefox".into()),
        ];

        let patches = appimage_env_patches(&vars);
        assert_eq!(
            patches,
            vec![
                EnvPatch::Remove("APPDIR".into()),
                EnvPatch::Remove("APPIMAGE".into()),
                EnvPatch::Remove("XDG_DATA_DIRS".into()),
                EnvPatch::Remove("LD_LIBRARY_PATH".into()),
                EnvPatch::Set("PATH".into(), "/usr/local/bin:/usr/bin".into()),
                EnvPatch::Remove("GIO_EXTRA_MODULES".into()),
                EnvPatch::Remove("GTK_DATA_PREFIX".into()),
            ]
        );
    }

    #[test]
    fn preserves_host_entries_alongside_appdir() {
        let vars = vec![
            ("APPDIR".into(), "/tmp/.mount_MIAabc/".into()),
            (
                "XDG_DATA_DIRS".into(),
                "/tmp/.mount_MIAabc/usr/share:/usr/local/share:/usr/share".into(),
            ),
            (
                "LD_LIBRARY_PATH".into(),
                "/tmp/.mount_MIAabc/usr/lib:/opt/gpu/lib".into(),
            ),
        ];

        let patches = appimage_env_patches(&vars);
        assert_eq!(
            patches,
            vec![
                EnvPatch::Remove("APPDIR".into()),
                EnvPatch::Set("XDG_DATA_DIRS".into(), "/usr/local/share:/usr/share".into()),
                EnvPatch::Set("LD_LIBRARY_PATH".into(), "/opt/gpu/lib".into()),
            ]
        );
    }
}
