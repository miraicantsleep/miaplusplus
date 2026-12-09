import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { toast } from "svelte-sonner";
import { t } from "$lib/i18n/locale.svelte";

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
  | { kind: "ready"; version: string; restarting: boolean };

/**
 * Installed copies update themselves: a new version downloads in the
 * background, is checked against MIA++'s update key, and installs silently
 * when the app closes. Restarting installs it right away.
 */
class DesktopUpdates {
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
    void invoke<boolean>("desktop_update_supported")
      .then((supported) => {
        if (!active || !supported) return;
        this.phase = { kind: "idle" };
        firstCheck = window.setTimeout(() => void this.check(true), 2500);
        interval = window.setInterval(
          () => void this.check(true),
          60 * 60 * 1000,
        );
      })
      .catch(() => {});
    return () => {
      active = false;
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
      const version = await invoke<string | null>("desktop_update_check", {
        progress,
      });
      if (!version) {
        this.phase = { kind: "latest" };
        return;
      }
      this.phase = { kind: "ready", version, restarting: false };
      if (background && this.#notifiedVersion !== version && !this.open) {
        this.#notifiedVersion = version;
        toast.info(t("Update ready"), {
          description: t("MIA++ {version} installs when you close the app.", {
            version,
          }),
          action: { label: t("Restart now"), onClick: () => this.restart() },
        });
      }
    } catch {
      // A background check that fails stays quiet; the next one retries.
      this.phase = background ? before : { kind: "failed" };
    }
  }

  async restart() {
    const ready = this.phase;
    if (ready.kind !== "ready" || ready.restarting) return;
    this.phase = { ...ready, restarting: true };
    try {
      // The app closes and reopens on the new version.
      await invoke("desktop_update_restart");
    } catch {
      this.phase = { ...ready, restarting: false };
      toast.error(t("Couldn't install the update. Try again."));
    }
  }
}

export const updates = new DesktopUpdates();
