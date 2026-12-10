import { invoke } from "@tauri-apps/api/core";
import { toast } from "svelte-sonner";
import { errorMessage } from "$lib/errors";
import { serviceMessage } from "$lib/i18n/locale.svelte";
import type { Language } from "$lib/i18n/messages";

const key = "mia-tray";
/** Set once the student answered whether MIA++ starts by itself, and emptied
 *  while it does: when that has ended by the next start, it was not ended here.
 *  The Windows installer can do that, so it is asked again. */
const askedKey = "mia-startup-asked";

function read(name: string): string | null {
  try {
    return localStorage.getItem(name);
  } catch {
    return null;
  }
}

function write(name: string, value: string) {
  try {
    localStorage.setItem(name, value);
  } catch {
    // Apply for this session only.
  }
}

/** The desktop's tray icon: what its menu says, whether closing the window
 *  leaves the app there, and whether the app starts there with the computer.
 *  Native code acts on all of it. */
class TrayPref {
  enabled = $state(true);
  /** The system keeps this one, and has the last word on it. `null` for a
   *  copy that is gone by the next start, such as one opened inside a zip. */
  startup = $state<boolean | null>(null);
  /** Whether to ask about that: once, and only while it is off. */
  unasked = $state(false);
  #loaded = false;

  load() {
    if (this.#loaded) return;
    this.#loaded = true;
    this.enabled = read(key) !== "false";
    void invoke("desktop_set_minimize_to_tray", {
      enabled: this.enabled,
    }).catch(() => {});
    void invoke<boolean | null>("desktop_autostart_get")
      .then((on) => {
        this.startup = on;
        this.unasked = on === false && !read(askedKey);
      })
      .catch(() => {});
  }

  speak(language: Language) {
    void invoke("desktop_set_language", { language }).catch(() => {});
  }

  set(value: boolean) {
    this.enabled = value;
    write(key, String(value));
    void invoke("desktop_set_minimize_to_tray", { enabled: value }).catch(
      () => {},
    );
    // Without the tray there is nowhere to wait after a start by itself.
    if (!value && this.startup) void this.setStartup(false);
  }

  async setStartup(value: boolean) {
    this.asked();
    this.startup = value;
    try {
      await invoke("desktop_autostart_set", { enabled: value });
      // Also when it was turned off again in the meantime.
      if (!this.startup) return;
      write(askedKey, "");
      if (!this.enabled) this.set(true);
    } catch (error) {
      this.startup = await invoke<boolean | null>(
        "desktop_autostart_get",
      ).catch(() => !value);
      toast.error(
        serviceMessage(
          errorMessage(
            error,
            "Could not change whether MIA++ starts with the computer.",
          ),
        ),
      );
    }
  }

  asked() {
    this.unasked = false;
    write(askedKey, "true");
  }
}

export const tray = new TrayPref();
