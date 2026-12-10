//! Cross-platform desktop autostart management (Linux XDG, macOS LaunchAgent,
//! Windows HKCU Run registry). Launches MIA++ with `--background` so it starts
//! quietly in the system tray when the user signs in to the OS.

pub const BACKGROUND_ARG: &str = "--background";

#[cfg(any(target_os = "linux", target_os = "macos", test))]
const APP_ID: &str = "com.mirai.miaplusplus";

#[cfg(any(target_os = "windows", test))]
const APP_NAME: &str = "MIA++";

#[cfg(target_os = "windows")]
const WINDOWS_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// Returns whether MIA++ was launched in silent background mode (`--background`).
pub fn started_in_background() -> bool {
    has_background_arg(std::env::args())
}

/// Returns whether the provided argument list requests silent background launch.
pub fn has_background_arg<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| arg.as_ref() == BACKGROUND_ARG)
}

/// Resolves the executable path that OS autostart should invoke.
/// On Linux AppImage builds, `APPIMAGE` holds the persistent bundle path rather
/// than the ephemeral `/tmp/.mount_*` mount point returned by `current_exe()`.
fn resolve_executable_path() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        let path = std::path::PathBuf::from(appimage);
        if !path.as_os_str().is_empty() && path.exists() {
            return path
                .into_os_string()
                .into_string()
                .map_err(|_| "Could not read the AppImage path for startup.".to_string());
        }
    }

    let exe = std::env::current_exe()
        .map_err(|_| "Could not locate the MIA++ executable.".to_string())?;
    exe.into_os_string()
        .into_string()
        .map_err(|_| "The MIA++ executable path contains unsupported characters.".to_string())
}

/// Escapes an argument for a FreeDesktop `.desktop` `Exec=` quoted string.
#[cfg(any(target_os = "linux", test))]
fn escape_desktop_exec_arg(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' | '"' | '`' | '$' => {
                out.push('\\');
                out.push(ch);
            }
            '%' => out.push_str("%%"),
            _ => out.push(ch),
        }
    }
    out
}

/// Formats the XDG autostart `.desktop` file content for Linux.
#[cfg(any(target_os = "linux", test))]
fn format_linux_desktop_entry(exe_path: &str) -> String {
    let escaped = escape_desktop_exec_arg(exe_path);
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name=MIA++\n\
         Comment=Keep MIA++ running in the background\n\
         Exec=\"{escaped}\" {BACKGROUND_ARG}\n\
         StartupNotify=false\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

/// Escapes XML special characters for a macOS LaunchAgent `.plist`.
#[cfg(any(target_os = "macos", test))]
fn escape_xml(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Formats the macOS LaunchAgent `.plist` content.
#[cfg(any(target_os = "macos", test))]
fn format_macos_launch_agent(exe_path: &str) -> String {
    let escaped = escape_xml(exe_path);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
           <key>Label</key>\n\
           <string>{APP_ID}</string>\n\
           <key>ProgramArguments</key>\n\
           <array>\n\
             <string>{escaped}</string>\n\
             <string>{BACKGROUND_ARG}</string>\n\
           </array>\n\
           <key>RunAtLoad</key>\n\
           <true/>\n\
           <key>KeepAlive</key>\n\
           <false/>\n\
           <key>ProcessType</key>\n\
           <string>Interactive</string>\n\
         </dict>\n\
         </plist>\n"
    )
}

/// Formats the Windows `HKCU\...\Run` command line string.
#[cfg(any(target_os = "windows", test))]
fn format_windows_run_command(exe_path: &str) -> String {
    let sanitized = exe_path.replace('"', "");
    format!("\"{sanitized}\" {BACKGROUND_ARG}")
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{APP_ID, format_linux_desktop_entry};
    use std::path::PathBuf;

    fn autostart_file_path() -> Result<PathBuf, String> {
        let base = if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            PathBuf::from(xdg)
        } else if let Some(home) = std::env::var_os("HOME")
            && !home.is_empty()
        {
            PathBuf::from(home).join(".config")
        } else {
            return Err("Could not determine your configuration folder for startup.".into());
        };
        Ok(base.join("autostart").join(format!("{APP_ID}.desktop")))
    }

    pub fn is_enabled() -> Result<bool, String> {
        let path = autostart_file_path()?;
        Ok(path.is_file())
    }

    pub fn set_enabled(enabled: bool, exe_path: &str) -> Result<(), String> {
        let path = autostart_file_path()?;
        if enabled {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|_| "Could not create the startup folder.".to_string())?;
            }
            let content = format_linux_desktop_entry(exe_path);
            std::fs::write(&path, content)
                .map_err(|_| "Could not save the startup entry.".to_string())?;
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err("Could not remove the startup entry.".to_string()),
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{APP_ID, format_macos_launch_agent};
    use std::path::PathBuf;

    fn launch_agent_path() -> Result<PathBuf, String> {
        let home = std::env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "Could not determine your home folder for startup.".to_string())?;
        Ok(PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join(format!("{APP_ID}.plist")))
    }

    pub fn is_enabled() -> Result<bool, String> {
        let path = launch_agent_path()?;
        Ok(path.is_file())
    }

    pub fn set_enabled(enabled: bool, exe_path: &str) -> Result<(), String> {
        let path = launch_agent_path()?;
        if enabled {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|_| "Could not create the LaunchAgents folder.".to_string())?;
            }
            let content = format_macos_launch_agent(exe_path);
            std::fs::write(&path, content)
                .map_err(|_| "Could not save the macOS startup entry.".to_string())?;
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err("Could not remove the macOS startup entry.".to_string()),
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{APP_NAME, WINDOWS_RUN_KEY, format_windows_run_command};
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn reg_command() -> Command {
        let mut command = Command::new("reg.exe");
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }

    pub fn is_enabled() -> Result<bool, String> {
        let output = reg_command()
            .args(["query", WINDOWS_RUN_KEY, "/v", APP_NAME])
            .output()
            .map_err(|_| "Could not read the Windows startup setting.".to_string())?;
        Ok(output.status.success())
    }

    pub fn set_enabled(enabled: bool, exe_path: &str) -> Result<(), String> {
        if enabled {
            let value = format_windows_run_command(exe_path);
            let output = reg_command()
                .args([
                    "add",
                    WINDOWS_RUN_KEY,
                    "/v",
                    APP_NAME,
                    "/t",
                    "REG_SZ",
                    "/d",
                    &value,
                    "/f",
                ])
                .output()
                .map_err(|_| "Could not enable automatic startup in Windows.".to_string())?;
            if !output.status.success() {
                return Err("Could not enable automatic startup in Windows.".to_string());
            }
        } else {
            let output = reg_command()
                .args(["delete", WINDOWS_RUN_KEY, "/v", APP_NAME, "/f"])
                .output()
                .map_err(|_| "Could not disable automatic startup in Windows.".to_string())?;
            if !output.status.success() && is_enabled()? {
                return Err("Could not disable automatic startup in Windows.".to_string());
            }
        }
        Ok(())
    }
}

pub fn is_enabled() -> Result<bool, String> {
    platform::is_enabled()
}

pub fn set_enabled(enabled: bool) -> Result<bool, String> {
    let exe_path = if enabled {
        resolve_executable_path()?
    } else {
        String::new()
    };
    platform::set_enabled(enabled, &exe_path)?;
    Ok(enabled)
}

#[tauri::command]
pub fn desktop_autostart_get(window: tauri::WebviewWindow) -> Result<bool, String> {
    crate::auth::authorize(&window)?;
    is_enabled()
}

#[tauri::command]
pub fn desktop_autostart_set(window: tauri::WebviewWindow, enabled: bool) -> Result<bool, String> {
    crate::auth::authorize(&window)?;
    set_enabled(enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_background_cli_flag() {
        assert!(has_background_arg(["miaplusplus", "--background"]));
        assert!(!has_background_arg(["miaplusplus"]));
        assert!(!has_background_arg(["miaplusplus", "--background=false"]));
    }

    #[test]
    fn formats_linux_desktop_entry_with_escaping() {
        let entry = format_linux_desktop_entry(r#"/opt/MIA++$100% "bin"/miaplusplus"#);
        assert!(entry.contains("Name=MIA++"));
        assert!(entry.contains(r#"Exec="/opt/MIA++\$100%% \"bin\"/miaplusplus" --background"#));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }

    #[test]
    fn formats_macos_launch_agent_with_xml_escaping() {
        let plist = format_macos_launch_agent("/Applications/MIA++ & Co.app/Contents/MacOS/MIA++");
        assert!(plist.contains("<string>com.mirai.miaplusplus</string>"));
        assert!(
            plist
                .contains("<string>/Applications/MIA++ &amp; Co.app/Contents/MacOS/MIA++</string>")
        );
        assert!(plist.contains("<string>--background</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>"));
    }

    #[test]
    fn formats_windows_run_command() {
        let cmd = format_windows_run_command(r"C:\Program Files\MIA++\MIA++.exe");
        assert_eq!(cmd, r#""C:\Program Files\MIA++\MIA++.exe" --background"#);
        assert_eq!(APP_NAME, "MIA++");
    }
}
