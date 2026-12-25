import { invoke } from "@tauri-apps/api/core";
import { untrack } from "svelte";
import { android } from "$lib/platform";

export type ThemePreference = "system" | "light" | "dark";

const storageKey = "mia-theme";

function readPreference(): ThemePreference {
  try {
    const saved = localStorage.getItem(storageKey);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // Storage can be unavailable; fall back to the system appearance.
  }
  return "system";
}

/** Appearance preference shared by the menu, palette and login screen. */
class Theme {
  preference = $state<ThemePreference>("system");
  resolved = $state<"light" | "dark">("light");
  #media: MediaQueryList | undefined;

  /** Untracked so a calling effect never re-runs and drops the listener. */
  mount() {
    return untrack(() => this.#mount());
  }

  #mount() {
    this.#media = matchMedia("(prefers-color-scheme: dark)");
    this.preference = readPreference();
    const sync = () => this.#apply();
    this.#media.addEventListener("change", sync);
    this.#apply();
    return () => this.#media?.removeEventListener("change", sync);
  }

  set(preference: ThemePreference) {
    this.preference = preference;
    try {
      localStorage.setItem(storageKey, preference);
    } catch {
      // Keep the choice for this session only.
    }
    this.#apply();
  }

  #apply() {
    this.resolved =
      this.preference === "system"
        ? this.#media?.matches
          ? "dark"
          : "light"
        : this.preference;
    const root = document.documentElement;
    if (!root.dataset.previewTheme) root.dataset.theme = this.resolved;
    // The icons in the system bars are Android's, and the phone can be in the
    // other mode. It also keeps a picked theme for the next start.
    if (android)
      void invoke("android_set_dark", {
        dark: this.resolved === "dark",
        chosen: this.preference !== "system",
      }).catch(() => {});
  }
}

export const theme = new Theme();

export const themeOptions = [
  { value: "system", label: "System", icon: "desktop" },
  { value: "light", label: "Light", icon: "sun" },
  { value: "dark", label: "Dark", icon: "moon" },
] as const;
