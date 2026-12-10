import { invoke } from "@tauri-apps/api/core";
import { toast } from "svelte-sonner";
import { errorMessage } from "$lib/errors";
import { t, serviceMessage } from "$lib/i18n/locale.svelte";
import { android } from "$lib/platform";
import {
  readBackgroundSetupDone,
  readRunInBackgroundPref,
  shouldShowBackgroundSetup,
  writeBackgroundSetupDone,
  writeRunInBackgroundPref,
} from "./background";

/**
 * Desktop background preferences synced with the Rust tray and OS autostart
 * modules: keeping MIA++ in the tray (with periodic sync) and launching
 * automatically at OS sign-in.
 */
class BackgroundPrefs {
  runInBackground = $state(true);
  autostart = $state(false);
  autostartBusy = $state(false);
  setupOpen = $state(false);
  loaded = $state(false);
  #setupDone = $state(true);
  #loading: Promise<void> | null = null;

  load(): Promise<void> {
    if (android) {
      this.loaded = true;
      return Promise.resolve();
    }
    if (this.#loading) return this.#loading;
    this.#loading = this.#loadInner();
    return this.#loading;
  }

  async #loadInner() {
    this.runInBackground = readRunInBackgroundPref();
    this.#setupDone = readBackgroundSetupDone();

    try {
      await invoke("desktop_set_minimize_to_tray", {
        enabled: this.runInBackground,
      });
    } catch {
      // Keep the saved preference; the next toggle will sync again.
    }

    try {
      const enabled = await invoke<boolean>("desktop_autostart_get");
      this.autostart = enabled;
      if (enabled && !this.#setupDone) {
        // Already configured (for example during the Windows installer).
        this.#markSetupDone();
      }
    } catch {
      // Leave autostart as false if the OS setting cannot be read.
    }

    this.loaded = true;
  }

  maybePromptSetup(context: {
    native: boolean;
    demo: boolean;
    signedIn: boolean;
  }) {
    if (
      shouldShowBackgroundSetup({
        ...context,
        android,
        loaded: this.loaded,
        setupDone: this.#setupDone,
        autostartEnabled: this.autostart,
      })
    ) {
      this.setupOpen = true;
    }
  }

  async setRunInBackground(value: boolean): Promise<boolean> {
    if (android) return false;
    const previous = this.runInBackground;
    this.runInBackground = value;
    writeRunInBackgroundPref(value);
    try {
      await invoke("desktop_set_minimize_to_tray", { enabled: value });
      return true;
    } catch (error) {
      this.runInBackground = previous;
      writeRunInBackgroundPref(previous);
      toast.error(
        serviceMessage(
          errorMessage(
            error,
            t("Could not update the background setting. Please try again."),
          ),
        ),
      );
      return false;
    }
  }

  async setAutostart(value: boolean): Promise<boolean> {
    if (android || this.autostartBusy) return false;
    this.autostartBusy = true;
    try {
      const applied = await invoke<boolean>("desktop_autostart_set", {
        enabled: value,
      });
      this.autostart = applied;
      if (applied && !this.runInBackground) {
        await this.setRunInBackground(true);
      }
      return true;
    } catch (error) {
      toast.error(
        serviceMessage(
          errorMessage(
            error,
            t("Could not update the automatic startup setting."),
          ),
        ),
      );
      return false;
    } finally {
      this.autostartBusy = false;
    }
  }

  async completeSetup(choices: {
    runInBackground: boolean;
    autostart: boolean;
  }) {
    this.#markSetupDone();
    this.setupOpen = false;
    try {
      if (choices.runInBackground !== this.runInBackground) {
        await this.setRunInBackground(choices.runInBackground);
      }
      if (choices.autostart !== this.autostart) {
        await this.setAutostart(choices.autostart);
      }
    } catch {
      // Individual setters report any errors via toast.
    }
  }

  dismissSetup() {
    this.#markSetupDone();
    this.setupOpen = false;
  }

  #markSetupDone() {
    this.#setupDone = true;
    writeBackgroundSetupDone();
  }
}

export const background = new BackgroundPrefs();
