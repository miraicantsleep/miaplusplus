import { invoke, isTauri } from "@tauri-apps/api/core";
import { errorMessage } from "$lib/errors";
import { notifications } from "$lib/workspace/notify/notifications.svelte";
import { listen } from "@tauri-apps/api/event";
import { untrack } from "svelte";

export const appNames = {
  mia: "MIA",
  classroom: "Classroom",
  kemahasiswaan: "Kemahasiswaan",
};

type Phase =
  | "checking"
  | "signing_in"
  | "signing_out"
  | "signed_in"
  | "signed_out"
  | "error";

type AuthStatus = {
  state: Phase;
  revision: number;
  name?: string | null;
  username?: string | null;
  /** Degree level from MIA ("S1", "S2", "S3", "D3", "D4"), when it says. */
  degree?: string | null;
  message?: string | null;
  /** The sign-in ran out; the student did not end it. */
  expired?: boolean;
  apps: {
    app: keyof typeof appNames;
    state: "checking" | "connected" | "failed";
    message?: string | null;
  }[];
};

type AuthCommand =
  | "auth_get_status"
  | "auth_start_login"
  | "auth_cancel_login"
  | "auth_logout"
  | "auth_connect_apps"
  | "auth_forget_session";

export class AuthSession {
  status = $state<AuthStatus>({ state: "checking", revision: 0, apps: [] });
  message = $state("");
  native = $state(false);
  pending = $state(false);
  busy = $derived(
    this.pending ||
      ["checking", "signing_in", "signing_out"].includes(this.status.state),
  );
  #disposed = false;

  #apply(next: AuthStatus) {
    if (this.#disposed || next.revision < this.status.revision) return;
    this.status = next;
    this.message = "";
  }

  async action(command: AuthCommand) {
    if (this.pending || this.#disposed) return;
    this.message = "";
    if (!this.native) {
      this.message = "Open the MIA++ app to sign in with your ITS account.";
      return;
    }
    this.pending = true;
    const revision = this.status.revision;
    try {
      const next = await invoke<AuthStatus>(command);
      if (command === "auth_forget_session" && next.state === "signed_out") {
        notifications.clearAccountData();
        // Android keeps its planned reminders and the background check's
        // settings after a sign-out unless told. The workspace does that when
        // it is open, but this runs from the login page.
        void notifications.schedule([]);
        void notifications.configureBackground(null);
      }
      this.#apply(next);
    } catch (error) {
      if (this.#disposed || this.status.revision > revision) return;
      if (command === "auth_get_status")
        this.status = { ...this.status, state: "error" };
      this.message = errorMessage(
        error,
        "Could not complete this action. Please retry.",
      );
    } finally {
      this.pending = false;
    }
  }

  /**
   * Connect to the desktop backend. Untracked: it writes and then reads
   * `native`, which inside an effect would re-run the effect, run this
   * cleanup and leave the session disposed (stuck on "checking").
   */
  mount() {
    return untrack(() => this.#mount());
  }

  #mount() {
    this.native = isTauri();
    let unlisten: (() => void) | undefined;
    if (this.native) {
      // ITS apps see this webview's browser, not a custom client name.
      void invoke("auth_set_browser_agent", {
        agent: navigator.userAgent,
      }).catch(() => {});
      listen<AuthStatus>("auth:changed", ({ payload }) => this.#apply(payload))
        .then((stop) => {
          if (this.#disposed) stop();
          else {
            unlisten = stop;
            void this.action("auth_get_status");
          }
        })
        .catch(() => {
          if (this.#disposed) return;
          this.status = { ...this.status, state: "error" };
          this.message = "Could not connect to MIA++. Please restart the app.";
        });
    } else {
      this.status = { state: "signed_out", revision: 0, apps: [] };
    }
    return () => {
      this.#disposed = true;
      unlisten?.();
    };
  }
}
