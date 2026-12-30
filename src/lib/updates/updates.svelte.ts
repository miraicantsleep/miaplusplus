import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { toast } from "svelte-sonner";
import { t } from "$lib/i18n/locale.svelte";
import { openExternalUrl } from "$lib/open-url";
import { android } from "$lib/platform";

export const repoUrl = "https://github.com/miraicantsleep/miaplusplus";
export const releasesUrl = `${repoUrl}/releases`;

/** The updater commands: `desktop_update_*`, or `android_update_*`. */
const command = (name: "supported" | "check") =>
  `${android ? "android" : "desktop"}_update_${name}`;

/**
 * Where the self-update stands. Each state carries only what is true in it,
 * so "ready" can't also be "failed", and a version exists only once one has
 * downloaded.
 */
export type UpdatePhase =
  | { kind: "unsupported" }
  | { kind: "idle" }
  | { kind: "checking"; downloading: boolean }
  | { kind: "latest" }
  | { kind: "failed" }
  | {
      kind: "ready";
      version: string;
      restarting: boolean;
      /** Android: installs on its own once MIA++ is in the background. */
      silent: boolean;
    };

/**
 * How an install on Android ended that did not replace the app. The update is
 * gone when `missing`, and still ready otherwise.
 */
type InstallOutcome = "missing" | "cancelled" | "failed";

/**
 * Installed copies update themselves: a new version downloads in the
 * background, is checked against MIA++'s update key, and installs silently
 * when the app quits, which closing the window to the tray does not do.
 * Restarting installs it right away.
 *
 * On Android, Android's installer replaces the app. Once Android lets MIA++
 * update itself without asking (Android 12+, after MIA++ installed one
 * update itself), the update installs when the user leaves the app;
 * otherwise "Update now" installs it after one confirmation.
 */
class AppUpdates {
  phase = $state<UpdatePhase>({ kind: "unsupported" });
  open = $state(false);
  #notifiedVersion: string | null = null;

  mount() {
    if (!isTauri()) return;
    let active = true;
    let firstCheck: number | undefined;
    let interval: number | undefined;
    let unlisten: (() => void) | undefined;
    void listen("tray-check-updates", () => {
      if (active) this.show(true);
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {});
    const leave = () => {
      if (document.visibilityState === "hidden") void this.installSilently();
    };
    if (android) document.addEventListener("visibilitychange", leave);
    void invoke<boolean>(command("supported"))
      .then((supported) => {
        if (!active || !supported) return;
        this.phase = { kind: "idle" };
        firstCheck = window.setTimeout(() => void this.check(true), 2500);
        // A phone checks only while the app is open: an update found in the
        // background could not install until the app is left again anyway.
        interval = window.setInterval(
          () => {
            if (android && document.visibilityState === "hidden") return;
            void this.check(true);
          },
          60 * 60 * 1000,
        );
      })
      .catch(() => {});
    return () => {
      active = false;
      if (android) document.removeEventListener("visibilitychange", leave);
      unlisten?.();
      window.clearTimeout(firstCheck);
      window.clearInterval(interval);
    };
  }

  show(autoCheck = false) {
    this.open = true;
    if (autoCheck) void this.check();
  }

  async check(background = false) {
    const before = this.phase;
    // A downloaded update stays ready; checking again would find the same one.
    if (
      before.kind === "unsupported" ||
      before.kind === "checking" ||
      before.kind === "ready"
    )
      return;
    this.phase = { kind: "checking", downloading: false };
    const progress = new Channel<null>();
    progress.onmessage = () => {
      if (this.phase.kind === "checking")
        this.phase = { kind: "checking", downloading: true };
    };
    try {
      // A background check on Android leaves the download for Wi-Fi.
      const version = await invoke<string | null>(command("check"), {
        progress,
        background,
      });
      if (!version) {
        this.phase = { kind: "latest" };
        return;
      }
      const silent =
        android &&
        (await invoke<boolean>("android_update_silent").catch(() => false));
      this.phase = { kind: "ready", version, restarting: false, silent };
      if (!background) return;
      // The notice stays for seconds, and the window may be in the tray.
      if (android || document.hasFocus()) this.#announce();
      else
        window.addEventListener("focus", () => this.#announce(), {
          once: true,
        });
    } catch {
      // A background check that fails stays quiet; the next one retries.
      this.phase = background ? before : { kind: "failed" };
    }
  }

  #announce() {
    if (this.phase.kind !== "ready" || this.phase.restarting || this.open)
      return;
    const { version, silent } = this.phase;
    if (this.#notifiedVersion === version) return;
    this.#notifiedVersion = version;
    toast.info(t("Update ready"), {
      description: android
        ? silent
          ? t("MIA++ {version} installs when you leave the app.", { version })
          : t("MIA++ {version} is ready to install.", { version })
        : t("MIA++ {version} installs when you quit the app.", { version }),
      action: {
        label: android ? t("Update now") : t("Restart now"),
        onClick: () => this.restart(),
      },
    });
  }

  async restart() {
    const ready = this.phase;
    if (ready.kind !== "ready" || ready.restarting) return;
    this.phase = { ...ready, restarting: true };
    try {
      if (!android) {
        // The app closes and reopens on the new version.
        await invoke("desktop_update_restart");
        return;
      }
      // Android replaces the app and closes it once the update is in, so an
      // answer means that it is not: also when its question was left.
      const outcome = await invoke<InstallOutcome>("android_update_install");
      this.phase =
        outcome === "missing"
          ? { kind: "idle" }
          : { ...ready, restarting: false, silent: false };
      if (outcome !== "cancelled") this.#couldNotInstall();
    } catch {
      this.phase = { ...ready, restarting: false };
      this.#couldNotInstall();
    }
  }

  /** Android: install a ready update while the user is away from the app. */
  async installSilently() {
    const ready = this.phase;
    if (ready.kind !== "ready" || !ready.silent || ready.restarting) return;
    this.phase = { ...ready, restarting: true };
    try {
      // Android closes the app when the update is in. Refused, it stays ready
      // for "Update now"; the next check gets a cleared one again.
      const outcome = await invoke<InstallOutcome>("android_update_install");
      this.phase =
        outcome === "missing"
          ? { kind: "idle" }
          : { ...ready, restarting: false, silent: false };
    } catch {
      this.phase = { ...ready, restarting: false, silent: false };
    }
  }

  /** An APK from the releases page installs even where this did not. */
  #couldNotInstall() {
    toast.error(t("Couldn't install the update. Try again."), {
      action: android
        ? {
            label: t("Releases"),
            onClick: () => void openExternalUrl(releasesUrl).catch(() => {}),
          }
        : undefined,
    });
  }
}

export const updates = new AppUpdates();
