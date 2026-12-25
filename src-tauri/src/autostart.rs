//! Starting MIA++ by itself when the student signs in to the computer. The
//! system keeps that setting: Windows in the student's own registry, macOS as
//! a launch agent, Linux as an autostart entry. Such a start says so with
//! [`BY_ITSELF`], and the app then waits in the tray.
use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{AppHandle, Manager};

const BY_ITSELF: &str = "--background";
const NAME: &str = "MIA++";
const IDENTIFIER: &str = "com.mirai.miaplusplus";
const CHANGE_ERROR: &str = "Could not change whether MIA++ starts with the computer.";
/// Without it macOS slows an agent down, also once its window is open.
const AGENT: &str = "<key>ProcessType</key><string>Interactive</string>";

/// Whether these arguments come from the system's entry and not the student.
pub fn by_itself<A: PartialEq<str>>(args: impl IntoIterator<Item = A>) -> bool {
    args.into_iter().any(|arg| arg == *BY_ITSELF)
}

/// "Restart now" hands the arguments of this start on to the next one, which
/// would then hide the window the student was using. This note prevents that.
pub fn restarting(app: &AppHandle) {
    if by_itself(std::env::args_os())
        && let Some(note) = note(app)
    {
        // On macOS nothing else needs this folder, so it may not be there.
        let _ = note.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(note, []);
    }
}

/// Whether the student asked for this start with "Restart now".
pub fn restarted(app: &AppHandle) -> bool {
    note(app).is_some_and(|note| take(&note))
}

fn note(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_local_data_dir().ok()?.join("restarting"))
}

/// The note counts once and for a few minutes: after an update that failed,
/// the next start by itself may be days away.
fn take(note: &Path) -> bool {
    let recent = std::fs::metadata(note)
        .and_then(|note| note.modified())
        .is_ok_and(|at| {
            at.elapsed()
                .is_ok_and(|age| age < Duration::from_secs(10 * 60))
        });
    let _ = std::fs::remove_file(note);
    recent
}

/// Where the system finds this copy at the next start. `None` when it is gone
/// by then: a copy opened inside a zip, on a disk image or in macOS quarantine.
fn place() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    if let Some(image) = std::env::var_os("APPIMAGE").filter(|path| !path.is_empty()) {
        return Some(image.into());
    }
    let path = std::env::current_exe().ok()?;
    #[cfg(target_os = "macos")]
    if !crate::updates::installed_at(&path) {
        return None;
    }
    (!within(&path, &std::env::temp_dir())).then_some(path)
}

/// Windows may write the same folder in two ways, a long and a short one.
fn within(path: &Path, folder: &Path) -> bool {
    match (path.canonicalize(), folder.canonicalize()) {
        (Ok(path), Ok(folder)) => path.starts_with(folder),
        _ => path.starts_with(folder),
    }
}

/// The system's entry. Only turning it on needs to know where the app is.
fn entry(place: &Path) -> auto_launch::Result<AutoLaunch> {
    AutoLaunchBuilder::new()
        // Shown to the student, except on macOS, where it is an agent's label.
        .set_app_name(if cfg!(target_os = "macos") {
            IDENTIFIER
        } else {
            NAME
        })
        .set_app_path(&place.to_string_lossy())
        .set_args(&[BY_ITSELF])
        .set_bundle_identifiers(&[IDENTIFIER])
        .set_agent_extra_config(AGENT)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()
}

fn is_on() -> bool {
    let on = entry(Path::new(""))
        .and_then(|entry| entry.is_enabled())
        .unwrap_or(false);
    #[cfg(target_os = "linux")]
    let on = on
        && !std::env::home_dir()
            .map(|home| {
                home.join(".config/autostart")
                    .join(format!("{NAME}.desktop"))
            })
            .and_then(|path| std::fs::read_to_string(path).ok())
            .is_some_and(|entry| switched_off(&entry));
    on
}

/// Linux desktops can switch an entry off in their own settings. They keep the
/// file then, with a line that says so.
#[cfg(any(target_os = "linux", test))]
fn switched_off(entry: &str) -> bool {
    entry
        .lines()
        .filter_map(|line| line.split_once('='))
        .any(|(key, value)| {
            matches!(
                (key.trim(), value.trim()),
                ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false")
            )
        })
}

/// A development build leaves the entry to the installed copy.
fn turn(on: bool) -> auto_launch::Result<()> {
    if cfg!(debug_assertions) {
        Ok(())
    } else if on {
        let place = place().ok_or(auto_launch::Error::AppPathNotSpecified)?;
        entry(&place)?.enable()
    } else {
        entry(Path::new(""))?.disable()
    }
}

/// Points an entry that is on at this copy, since an update or the student may
/// have moved MIA++.
pub fn refresh() {
    // macOS can announce a new background item each time the file is written,
    // so it is left alone while it says the right thing.
    #[cfg(target_os = "macos")]
    if std::env::home_dir()
        .map(|home| home.join(format!("Library/LaunchAgents/{IDENTIFIER}.plist")))
        .and_then(|agent| std::fs::read_to_string(agent).ok())
        .zip(place())
        .is_some_and(|(agent, place)| starts(&agent, &place))
    {
        return;
    }
    if is_on() {
        let _ = turn(true);
    }
}

/// Whether a macOS agent already starts this copy the way it is to start.
#[cfg(any(target_os = "macos", test))]
fn starts(agent: &str, place: &Path) -> bool {
    let argument = |value: &str| agent.contains(&format!("<string>{value}</string>"));
    argument(&place.to_string_lossy()) && argument(BY_ITSELF) && agent.contains(AGENT)
}

/// macOS opens what ran at the last log-out again, and would do so with the
/// window in front although the entry starts MIA++ already.
#[cfg(target_os = "macos")]
pub fn only_the_entry_opens_it() {
    use objc2::{class, msg_send, runtime::AnyObject};
    if is_on() {
        // SAFETY: Tauri has created the application by now, and both methods
        // take and return nothing else. This runs on the main thread.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let _: () = msg_send![app, disableRelaunchOnLogin];
        }
    }
}

/// Whether MIA++ starts by itself, or `None` for a copy that cannot.
#[tauri::command(async)]
pub fn desktop_autostart_get(window: tauri::WebviewWindow) -> Result<Option<bool>, String> {
    crate::auth::authorize(&window)?;
    Ok(place().map(|_| is_on()))
}

#[tauri::command(async)]
pub fn desktop_autostart_set(window: tauri::WebviewWindow, enabled: bool) -> Result<(), String> {
    crate::auth::authorize(&window)?;
    turn(enabled).map_err(|_| CHANGE_ERROR.to_string())?;
    #[cfg(target_os = "macos")]
    let _ = window.run_on_main_thread(only_the_entry_opens_it);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_systems_own_start_is_by_itself() {
        let start = |args: &[&str]| by_itself(args.iter().copied().map(std::ffi::OsString::from));
        assert!(start(&["miaplusplus", "--background"]));
        assert!(!start(&["miaplusplus"]));
        assert!(!start(&["miaplusplus", "--background=false"]));
    }

    #[test]
    fn a_restart_the_student_asked_for_counts_once_and_not_for_long() {
        let folder = tempfile::tempdir().unwrap();
        let note = folder.path().join("restarting");
        assert!(!take(&note));
        std::fs::write(&note, []).unwrap();
        assert!(take(&note));
        assert!(!take(&note));
        let old = std::time::SystemTime::now() - Duration::from_secs(11 * 60);
        std::fs::File::create(&note)
            .unwrap()
            .set_modified(old)
            .unwrap();
        assert!(!take(&note));
        assert!(!note.exists());
    }

    #[test]
    fn a_copy_in_the_temporary_folder_does_not_stay() {
        let temp = tempfile::tempdir().unwrap();
        let copy = temp.path().join("Temp1_MIA++.zip").join("MIA++.exe");
        assert!(within(&copy, temp.path()));
        std::fs::create_dir(copy.parent().unwrap()).unwrap();
        std::fs::write(&copy, []).unwrap();
        assert!(within(&copy, temp.path()));
        let other = tempfile::tempdir().unwrap();
        assert!(!within(&copy, other.path()));
    }

    #[test]
    fn a_mac_agent_is_written_again_only_when_something_changed() {
        let place = Path::new("/Applications/MIA++.app/Contents/MacOS/miaplusplus");
        let agent = |place: &str, argument: &str| {
            format!("<array><string>{place}</string><string>{argument}</string></array>{AGENT}")
        };
        assert!(starts(&agent(&place.to_string_lossy(), BY_ITSELF), place));
        let elsewhere = format!("/Users/student{}", place.display());
        assert!(!starts(&agent(&elsewhere, BY_ITSELF), place));
        assert!(!starts(&agent(&place.to_string_lossy(), "--hidden"), place));
        let older = agent(&place.to_string_lossy(), BY_ITSELF).replace(AGENT, "");
        assert!(!starts(&older, place));
    }

    #[test]
    fn an_entry_switched_off_in_the_desktops_settings_is_off() {
        let entry =
            "[Desktop Entry]\nType=Application\nName=MIA++\nExec=\"/opt/MIA++\" --background\n";
        assert!(!switched_off(entry));
        assert!(!switched_off(&format!("{entry}Hidden=false\n")));
        assert!(!switched_off(&format!(
            "{entry}X-GNOME-Autostart-enabled=true\n"
        )));
        assert!(switched_off(&format!("{entry}Hidden=true\n")));
        assert!(switched_off(&format!(
            "{entry}X-GNOME-Autostart-enabled = false\n"
        )));
    }
}
