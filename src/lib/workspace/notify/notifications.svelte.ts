import { invoke } from "@tauri-apps/api/core";
import {
  Importance,
  Schedule,
  cancel,
  createChannel,
  isPermissionGranted,
  pending,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import { toast } from "svelte-sonner";
import {
  remindersToArm,
  type Notice,
  type NotifyPrefs,
  type PlannedNotice,
} from "./notify";
import type { BackgroundConfig } from "./background";

import { t } from "$lib/i18n/locale.svelte";
import { android } from "$lib/platform";

const channelId = "reminders";

const prefsKey = "mia-notifications";
const sentKey = "mia-notified";
const seenMaterialsKey = "mia-seen-materials";
/** Sent keys are kept this long after their event, then dropped. */
const keepFor = 2 * 24 * 60 * 60_000;
/** Upper bound on remembered material ids per account. */
const maxSeenMaterials = 2000;

/** `background`: Android checks for changes every few hours while closed. */
type Prefs = NotifyPrefs & { enabled: boolean; background: boolean };

function readPrefs(): Prefs {
  const prefs: Prefs = {
    enabled: true,
    classes: true,
    deadlines: true,
    materials: true,
    background: true,
  };
  try {
    const saved = JSON.parse(localStorage.getItem(prefsKey) ?? "null");
    if (saved && typeof saved === "object")
      for (const name of [
        "enabled",
        "classes",
        "deadlines",
        "materials",
        "background",
      ] as const)
        if (typeof saved[name] === "boolean") prefs[name] = saved[name];
  } catch {
    // Storage can be unavailable or damaged; use the defaults.
  }
  return prefs;
}

/** Remembered material module ids per signed-in username. */
function readSeenMaterials(): Map<string, Set<number>> {
  const seen = new Map<string, Set<number>>();
  try {
    const saved = JSON.parse(localStorage.getItem(seenMaterialsKey) ?? "null");
    if (saved && typeof saved === "object") {
      for (const [user, list] of Object.entries(saved)) {
        if (!Array.isArray(list)) continue;
        const ids = new Set<number>();
        for (const id of list) {
          if (typeof id === "number" && Number.isFinite(id)) ids.add(id);
        }
        seen.set(user, ids);
      }
    }
  } catch {
    // Start unseeded; the next live load will establish a quiet baseline.
  }
  return seen;
}

/** Sent reminder keys, with when their event happens, minus expired ones. */
function readSent(now: number): Map<string, number> {
  const sent = new Map<string, number>();
  try {
    const saved = JSON.parse(localStorage.getItem(sentKey) ?? "null");
    if (saved && typeof saved === "object")
      for (const [key, at] of Object.entries(saved))
        if (typeof at === "number" && at + keepFor > now) sent.set(key, at);
  } catch {
    // Start fresh; at worst a reminder repeats once.
  }
  return sent;
}

/** Desktop notification preferences and the reminders already sent. */
class Notifications {
  prefs = $state<Prefs>({
    enabled: true,
    classes: true,
    deadlines: true,
    materials: true,
    background: true,
  });
  #loaded = false;
  #sent = new Map<string, number>();
  #seenMaterials = new Map<string, Set<number>>();
  #permission: Promise<boolean> | null = null;
  #channel: Promise<void> | null = null;
  #scheduleRun = 0;
  /** Whether this session has armed its reminders with Android yet. */
  #armed = false;
  #merging: Promise<void> = Promise.resolve();

  /** Read saved state. Safe to call more than once; loads once per session. */
  load(now = Date.now()) {
    if (this.#loaded) return;
    this.#loaded = true;
    this.prefs = readPrefs();
    this.#sent = readSent(now);
    this.#seenMaterials = readSeenMaterials();
    this.#saveSent();
    if (android) {
      // Take in what background checks did while the app was away, now
      // and on every return, so nothing they sent is sent again.
      this.#merging = this.#mergeBackground();
      document.addEventListener("visibilitychange", () => {
        if (document.visibilityState === "visible")
          this.#merging = this.#mergeBackground();
      });
    }
    // Android 13+ starts with notifications off for every app. Ask once on
    // arrival, so the switch never reads "on" while Android blocks them; a
    // refusal turns it off and says where to allow them.
    if (android && this.prefs.enabled) void this.#allowed();
  }

  /** Settles once what background checks did has been taken in. */
  get ready(): Promise<void> {
    return this.#merging;
  }

  async #mergeBackground() {
    let results: unknown;
    try {
      results = await invoke("android_background_take");
    } catch {
      return;
    }
    if (!results || typeof results !== "object") return;
    const { sent, seen } = results as { sent?: unknown; seen?: unknown };
    if (sent && typeof sent === "object") {
      for (const [key, at] of Object.entries(sent))
        if (typeof at === "number" && at + keepFor > Date.now())
          this.#sent.set(key, at);
      this.#saveSent();
    }
    if (seen && typeof seen === "object")
      for (const [user, ids] of Object.entries(seen))
        if (Array.isArray(ids))
          this.rememberMaterials(
            user,
            ids.filter(
              (id): id is number =>
                typeof id === "number" && Number.isFinite(id),
            ),
          );
  }

  /**
   * Hand Android's background check what it needs, or `null` to turn it
   * off and forget it (signed out).
   */
  async configureBackground(config: BackgroundConfig | null) {
    if (!android) return;
    const enabled =
      config !== null && this.prefs.enabled && this.prefs.background;
    try {
      await invoke("android_background_configure", { config, enabled });
    } catch {
      // The check stays as it was; the next save tries again.
    }
  }

  get sent(): ReadonlySet<string> {
    return new Set(this.#sent.keys());
  }

  /**
   * The material ids already seen for this account, or `null` when this
   * device has not established a baseline yet (so the first live load stays
   * silent instead of announcing every existing file).
   */
  seenMaterials(user: string): ReadonlySet<number> | null {
    return this.#seenMaterials.get(user) ?? null;
  }

  /** Record material ids as seen for this account (merges, never drops). */
  rememberMaterials(user: string, ids: Iterable<number>) {
    let set = this.#seenMaterials.get(user);
    if (!set) {
      set = new Set<number>();
      this.#seenMaterials.set(user, set);
    }
    for (const id of ids) set.add(id);
    if (set.size > maxSeenMaterials) {
      const trimmed = [...set].slice(-maxSeenMaterials);
      set = new Set(trimmed);
      this.#seenMaterials.set(user, set);
    }
    this.#saveSeenMaterials();
  }

  async set(name: keyof Prefs, value: boolean) {
    if (name === "enabled" && value) {
      this.#permission = null;
      if (!(await this.#allowed())) return;
    }
    this.prefs[name] = value;
    this.#savePrefs();
  }

  #savePrefs() {
    try {
      localStorage.setItem(prefsKey, JSON.stringify(this.prefs));
    } catch {
      // Keep the choice for this session only.
    }
  }

  /** Show the notices and remember them so they are not sent again. */
  async deliver(notices: Notice[]) {
    if (!notices.length) return;
    // Mark first, so a tick during the permission check cannot send twice.
    for (const notice of notices) this.#sent.set(notice.key, notice.at);
    this.#saveSent();
    if (!(await this.#allowed())) return;
    if (android) await this.#ensureChannel();
    for (const { title, body } of notices)
      sendNotification({
        title,
        body,
        channelId: android ? channelId : undefined,
      });
  }

  /**
   * Hand Android the reminders to show while the app is closed: cancel the
   * pending ones that no longer apply and schedule the new ones. Scheduled
   * keys count as sent, so the live check does not repeat them.
   */
  async schedule(planned: PlannedNotice[]) {
    if (!android) return;
    const run = ++this.#scheduleRun;
    if (planned.length && !(await this.#allowed())) return;
    let waiting: number[];
    try {
      if (planned.length) await this.#ensureChannel();
      waiting = (await pending()).map((item) => item.id);
    } catch {
      return;
    }
    // A newer plan arrived while this one waited; let it win.
    if (run !== this.#scheduleRun) return;
    const wanted = new Set(planned.map((item) => item.id));
    const stale = waiting.filter((id) => !wanted.has(id));
    if (stale.length) await cancel(stale).catch(() => {});
    const fresh = remindersToArm(planned, waiting, this.#armed);
    if (!fresh.length) {
      this.#armed = true;
      return;
    }
    // `batch`, not `sendNotification`: only batched notifications are saved
    // by the plugin, which is what `pending()` reads and what Android
    // re-arms after a reboot.
    try {
      await invoke("plugin:notification|batch", {
        notifications: fresh.map((item) => ({
          id: item.id,
          channelId,
          title: item.title,
          body: item.body,
          schedule: Schedule.at(new Date(item.fireAt), false, true),
        })),
      });
    } catch {
      return;
    }
    this.#armed = true;
    for (const item of fresh) this.#sent.set(item.key, item.at);
    this.#saveSent();
  }

  #ensureChannel() {
    this.#channel ??= createChannel({
      id: channelId,
      name: "Reminders",
      description: "Classes starting soon and deadlines due soon.",
      importance: Importance.High,
    }).catch(() => {
      this.#channel = null;
    });
    return this.#channel;
  }

  /** Ask the OS once per session; turn reminders off if it says no. */
  #allowed() {
    this.#permission ??= (async () => {
      try {
        if (await isPermissionGranted()) return true;
        if ((await requestPermission()) === "granted") return true;
      } catch {
        // Treat a failed check as a refusal.
      }
      // Remembered, so a later launch does not ask (or complain) again.
      this.prefs.enabled = false;
      this.#savePrefs();
      toast.error(
        t(
          android
            ? "Notifications are blocked. Allow them in Settings › Apps › MIA++ › Notifications, then turn them on again."
            : "Notifications are blocked. Allow them for MIA++ in your device settings, then turn them on again.",
        ),
      );
      return false;
    })();
    return this.#permission;
  }

  /** Clear account-scoped reminder history and seen material IDs on sign-out. */
  clearAccountData() {
    this.#sent.clear();
    this.#seenMaterials.clear();
    try {
      localStorage.removeItem(sentKey);
      localStorage.removeItem(seenMaterialsKey);
      localStorage.removeItem("miaplusplus.materials.selection");
    } catch {
      // Storage may be unavailable.
    }
  }

  #saveSent() {
    try {
      localStorage.setItem(
        sentKey,
        JSON.stringify(Object.fromEntries(this.#sent)),
      );
    } catch {
      // Not persisted; a restart may repeat a reminder.
    }
  }

  #saveSeenMaterials() {
    try {
      const payload: Record<string, number[]> = {};
      for (const [user, ids] of this.#seenMaterials) payload[user] = [...ids];
      localStorage.setItem(seenMaterialsKey, JSON.stringify(payload));
    } catch {
      // Keep in memory for this session.
    }
  }
}

export const notifications = new Notifications();
