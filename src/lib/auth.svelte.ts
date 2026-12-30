import { invoke, isTauri } from "@tauri-apps/api/core";
import { errorMessage } from "$lib/errors";
import { notifications } from "$lib/workspace/notify/notifications.svelte";
import { phoneCalendar } from "$lib/workspace/calendar/phone.svelte";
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
  /** Also there while checking and after an error when the app can show this
   *  student's saved data, see `offline`. */
  username?: string | null;
  /** Degree level from MIA ("S1", "S2", "S3", "D3", "D4"), when it says. */
  degree?: string | null;
  message?: string | null;
  /** The sign-in ran out; the student did not end it. */
  expired?: boolean;
  /** A saved sign-in is there, and ITS could not be asked about it. */
  unchecked?: boolean;
  apps: {
    app: keyof typeof appNames;
    state: "checking" | "connected" | "failed";
    message?: string | null;
  }[];
};

type AuthCommand =
  | "auth_get_status"
  | "auth_check_again"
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
  /** ITS cannot be asked about the saved sign-in, or has not answered yet, so
   *  the app shows what it saved last. Nothing can be loaded until it has. */
  offline = $derived(
    !!this.status.username && ["checking", "error"].includes(this.status.state),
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
        phoneCalendar.forget();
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
    // An app opened before the network is up signs in once it is. The timer
    // is for one that started by itself while ITS was down: nobody looks at
    // its sign-in page. Whoever opens that page later does not have to press
    // anything either. A check keeps the button busy, for a minute when ITS
    // hangs, so after each one it is left free for as long. Saved data has no
    // such button, and is checked in view as well.
    let checked = 0;
    const checkAgain = () => {
      if (!this.status.unchecked) return;
      checked = Date.now();
      void this.action("auth_check_again");
    };
    const onFocus = () => {
      if (Date.now() - checked > 60_000) checkAgain();
    };
    window.addEventListener("online", checkAgain);
    window.addEventListener("focus", onFocus);
    const timer = setInterval(() => {
      if (this.offline || !document.hasFocus()) checkAgain();
    }, 10 * 60_000);
    if (this.native) {
      // ITS apps see this webview's browser, not a custom client name.
      void invoke("auth_set_browser_agent", {
        agent: navigator.userAgent,
      }).catch(() => {});
      listen<AuthStatus>("auth:changed", ({ payload }) => {
        this.#apply(payload);
        if (checked && payload.unchecked) checked = Date.now();
        // Said here because it may also come before the workspace is there: a
        // start by itself ends on a sign-in page that nobody sees.
        if (payload.expired) void notifications.signInEnded();
      })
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
      window.removeEventListener("online", checkAgain);
      window.removeEventListener("focus", onFocus);
      clearInterval(timer);
      unlisten?.();
    };
  }
}
