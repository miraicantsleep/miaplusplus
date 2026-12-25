import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { runInThisContext } from "node:vm";
import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { build, type Rolldown } from "vite";
import { vi } from "vitest";

type Store = typeof import("./store.svelte");
type Args = Record<string, unknown>;
type Service = "mia" | "classroom" | "kemahasiswaan";
type ServiceState = "checking" | "connected" | "failed";
type Services = Partial<Record<Service, ServiceState>>;

type Options = {
  android?: boolean;
  /** Each command's answer: a value, or a function of its arguments that can
   *  throw the sentence the command rejects with. */
  answers?: Record<string, unknown>;
  /** The states of the services at launch, all connected unless given. */
  services?: Services;
  /** ITS did not answer about the saved sign-in: the app opens on the data it
   *  saved last. */
  offline?: boolean;
  /** What local storage holds from the last session. */
  saved?: Record<string, string>;
};

// Required, not imported: the compiler is one file this way, and hundreds that
// take seconds to load the other.
const { compileModule }: typeof import("svelte/compiler") = createRequire(
  import.meta.url,
)("svelte/compiler");

const path = (relative: string) =>
  fileURLToPath(new URL(relative, import.meta.url));

/** Modules that need a page to draw on, with what stands in for them. */
const stubs: Record<string, string> = {
  "$app/navigation":
    "export const goto = async (url) => { window.visited.push(url); };",
  "svelte-sonner": "export const toast = window.toast;",
};

/** Freezes time at `now`; only `wait` and `away` move it on. */
export function startClock(now: number) {
  vi.useFakeTimers({
    now,
    toFake: [
      "setTimeout",
      "clearTimeout",
      "setInterval",
      "clearInterval",
      "Date",
    ],
  });
}

/** Real time again, without the stand-ins `launch` put in place. */
export function stopClock() {
  vi.useRealTimers();
  vi.unstubAllGlobals();
}

/**
 * The store as one script, with its runes compiled for the browser. Tests run
 * in plain Node without the Svelte plugin, so they cannot import it directly.
 */
export async function compileStore(): Promise<string> {
  const [{ output }] = (await build({
    configFile: false,
    root: path("../../../.."),
    logLevel: "error",
    plugins: [
      {
        name: "stubs",
        enforce: "pre",
        resolveId: (id) => (id in stubs ? `\0${id}` : undefined),
        load: (id) => stubs[id.replace("\0", "")],
      },
      {
        name: "runes",
        // Runs after Vite took the types out, which the compiler cannot read.
        transform: (code, id) =>
          id.endsWith(".svelte.ts")
            ? compileModule(code, { filename: id }).js.code
            : undefined,
      },
    ],
    resolve: {
      alias: { $lib: path("../..") },
      conditions: ["module", "browser", "production"],
    },
    build: {
      write: false,
      minify: false,
      target: "esnext",
      lib: { entry: path("store.svelte.ts"), name: "store", formats: ["iife"] },
    },
  })) as Rolldown.RolldownOutput[];
  return `(() => {${output[0].code}\nreturn store;})()`;
}

/** A signed-in student whose services all answer, with nothing to show. */
const quiet: Record<string, unknown> = {
  snapshot_load: null,
  classroom_get_timeline: {
    deadlines: [],
    from: 0,
    through: 0,
    refreshedAt: 0,
  },
  classroom_get_submissions: { statuses: [], undated: [], complete: true },
  classroom_get_finished: { finished: [], complete: true },
  classroom_get_announcements: { posts: [], coursesChecked: 0, complete: true },
  classroom_get_materials: { courses: [], complete: true },
  classroom_get_courses: [],
  mia_get_schedule: [],
  mia_get_attendance: { courses: [], stats: null, all: [] },
  mia_get_teaching_week: 12,
  "plugin:notification|get_pending": [],
};

/**
 * Starts the store as at launch, on a stand-in for the page and for Rust, and
 * hands `open` its modules to mount. Needs fake timers, which it also drives.
 */
export async function launch<T>(
  script: string,
  open: (store: Store) => T,
  {
    android = false,
    answers = {},
    offline = false,
    services = offline
      ? { mia: "failed", classroom: "failed", kemahasiswaan: "failed" }
      : {},
    saved = {},
  }: Options = {},
) {
  const calls: { command: string; args: Args }[] = [];
  const notified: string[] = [];
  const toasts: string[] = [];
  const visited: string[] = [];
  const toast = (title: string, { description = "" } = {}) =>
    toasts.push(`${title} ${description}`.trim());
  const replies = { ...quiet, ...answers };
  const storage = new Map(Object.entries(saved));
  const page = Object.assign(new EventTarget(), {
    visibilityState: "visible",
    documentElement: {},
    hasFocus: () => false,
  });
  const device = {
    userAgent: android ? "Android" : "Windows",
    language: "en",
    onLine: true,
  };
  vi.stubGlobal(
    "window",
    Object.assign(new EventTarget(), {
      crypto,
      setTimeout,
      clearTimeout,
      setInterval,
      clearInterval,
      toast: { error: toast, info: toast },
      visited,
      Notification: class {
        static permission = "granted";
        constructor(title: string) {
          notified.push(title);
        }
      },
    }),
  );
  vi.stubGlobal("document", page);
  vi.stubGlobal("navigator", device);
  vi.stubGlobal("location", { search: "" });
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  vi.stubGlobal("isTauri", true);
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => storage.set(key, value),
    removeItem: (key: string) => storage.delete(key),
  });

  let status = {
    state: offline ? "error" : "signed_in",
    services: { ...services },
    expired: false,
  };
  let revision = 0;
  const current = () => ({
    state: status.state,
    expired: status.expired,
    unchecked: status.state === "error",
    message: status.state === "error" ? "Check your connection." : null,
    revision: ++revision,
    name: "Student",
    username: "student",
    apps: (["mia", "classroom", "kemahasiswaan"] as const).map((app) => ({
      app,
      state: status.services[app] ?? "connected",
    })),
  });
  replies.auth_get_status ??= current;
  // Rust leaves everything else as it is until ITS has answered.
  replies.auth_check_again ??= () => {
    status.state = "checking";
    return current();
  };
  // Rust connects every failed service again, unless one is still on its way.
  replies.auth_connect_apps ??= () => {
    const states = Object.entries(status.services);
    if (!states.some(([, state]) => state === "checking"))
      for (const [app, state] of states)
        if (state === "failed") status.services[app as Service] = "checking";
    return current();
  };
  mockIPC(
    (command, args) => {
      calls.push({ command, args: (args ?? {}) as Args });
      const reply = replies[command];
      return typeof reply === "function" ? reply(args) : structuredClone(reply);
    },
    { shouldMockEvents: true },
  );

  const store = runInThisContext(script, { filename: "store.js" }) as Store;
  /** Lets this much time pass, and everything that is due by then finish. */
  const wait = async (time = 0) => {
    await vi.advanceTimersByTimeAsync(time);
  };
  const show = (state: "visible" | "hidden") => {
    page.visibilityState = state;
    page.dispatchEvent(new Event("visibilitychange"));
  };
  let opened!: T;
  const close = store.mount(() => {
    opened = open(store);
  });
  await wait();
  calls.length = 0;
  return {
    opened,
    store,
    close,
    wait,
    device,
    notified,
    toasts,
    /** The pages the app went to by itself. */
    visited,
    /** Can be changed between steps; the next call gets the new answer. */
    replies,
    /** The arguments of every call to a command since the last `forget`, and
     *  at first since everything that launching starts had been answered. */
    calls: (command: string) =>
      calls.filter((call) => call.command === command).map(({ args }) => args),
    /** The data read from ITS since then. */
    reads: () =>
      calls
        .map(({ command }) => command)
        .filter((command) => /^(classroom|mia|skem)_get_/.test(command)),
    forget() {
      calls.length = 0;
    },
    /** Services report these states, the others staying as they were. */
    async report(changed: Services, state = status.state, expired = false) {
      const services = { ...status.services, ...changed };
      status = { state, services, expired };
      await emit("auth:changed", current());
      await wait();
    },
    /** The app is out of view this long and comes back, with its timers
     *  stopped meanwhile, as on a phone or a sleeping laptop. */
    async away(time: number) {
      show("hidden");
      vi.setSystemTime(Date.now() + time);
      show("visible");
      window.dispatchEvent(new Event("focus"));
      await wait();
    },
    /** The window gets focus without having been hidden, as far as the page
     *  can tell: what opening it from the Windows tray looks like. */
    async focus() {
      window.dispatchEvent(new Event("focus"));
      await wait();
    },
  };
}
