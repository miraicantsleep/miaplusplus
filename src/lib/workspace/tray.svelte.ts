import { invoke } from "@tauri-apps/api/core";

const key = "mia-tray";

function readPref(): boolean {
  try {
    const raw = localStorage.getItem(key);
    if (raw === "false") return false;
    if (raw === "true") return true;
  } catch {
    // Keep default when storage is unavailable.
  }
  return true;
}

/** Desktop close-to-tray preference synced with the Rust window handler. */
class TrayPref {
  enabled = $state(true);
  #loaded = false;

  load() {
    if (this.#loaded) return;
    this.#loaded = true;
    this.enabled = readPref();
    void invoke("desktop_set_minimize_to_tray", {
      enabled: this.enabled,
    }).catch(() => {});
  }

  set(value: boolean) {
    this.enabled = value;
    try {
      localStorage.setItem(key, String(value));
    } catch {
      // Apply for this session only.
    }
    void invoke("desktop_set_minimize_to_tray", { enabled: value }).catch(
      () => {},
    );
  }
}

export const tray = new TrayPref();
