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
  notificationText,
  remindersToArm,
  savedMaterialIds,
  savedPrefs,
  savedSent,
  type Notice,
  type PlannedNotice,
  type SavedPrefs,
} from "./notify";
import type { BackgroundConfig } from "./background";

import { t } from "$lib/i18n/locale.svelte";
import { android } from "$lib/platform";

const channelId = "reminders";

const prefsKey = "mia-notifications";
const sentKey = "mia-notified";
const seenMaterialsKey = "mia-seen-materials";
/** Upper bound on remembered material ids per account. */
const maxSeenMaterials = 2000;

/** What is stored under `key`: null when storage is unavailable or damaged. */
function stored(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null");
  } catch {
    return null;
  }
}

/** Desktop notification preferences and the reminders already sent. */
class Notifications {
  prefs = $state(savedPrefs(null));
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
    this.prefs = savedPrefs(stored(prefsKey));
    // With nothing stored, at worst a reminder repeats once, and the next
    // live load of materials sets a quiet baseline.
    this.#sent = savedSent(stored(sentKey), now);
    this.#seenMaterials = savedMaterialIds(stored(seenMaterialsKey));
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
    for (const [key, at] of savedSent(sent, Date.now()))
      this.#sent.set(key, at);
    this.#saveSent();
    for (const [user, ids] of savedMaterialIds(seen))
      this.rememberMaterials(user, ids);
  }

  /**
   * Hand Android's background check what it needs, or `null` to turn it
   * off and forget it (signed out).
   */
  async configureBackground(config: BackgroundConfig | null) {
    if (!android) return;
    const enabled =
      config !== null &&
      (this.prefs.enabled || !!config.calendar) &&
      this.prefs.background;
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

  async set(name: keyof SavedPrefs, value: boolean) {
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
    for (const notice of notices)
      sendNotification({
        ...notificationText(notice),
        channelId: android ? channelId : undefined,
      });
  }

  /**
   * Say that the sign-in ran out, which stops the reminders on a desktop: the
   * app may be in the tray, where nobody sees its sign-in page. Android has
   * the week's reminders already.
   */
  async signInEnded() {
    if (android) return;
    this.load();
    if (!this.prefs.enabled || document.hasFocus()) return;
    if (!(await this.#allowed())) return;
    sendNotification({
      title: t("Sign in to MIA++ again"),
      body: t(
        "Your ITS sign-in has ended. Reminders start again once you sign in.",
      ),
    });
  }

  /**
   * Hand Android the reminders to show while the app is closed: cancel the
   * pending ones that no longer apply and schedule the new ones. Scheduled
   * keys count as sent, so the live check does not repeat them.
   *
   * `outdated` is for a plan made while newer data is on its way. A
   * background check may know better than such a plan, so it cancels nothing
   * and brings nothing back; the plan from the newer data settles that.
   */
  async schedule(planned: PlannedNotice[], outdated = false) {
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
    const stale = outdated ? [] : waiting.filter((id) => !wanted.has(id));
    if (stale.length) await cancel(stale).catch(() => {});
    const fresh = remindersToArm(
      planned,
      waiting,
      this.#armed,
      outdated ? this.sent : undefined,
    );
    if (!fresh.length) {
      this.#armed ||= !outdated;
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
          ...notificationText(item),
          schedule: Schedule.at(new Date(item.fireAt), false, true),
        })),
      });
    } catch {
      return;
    }
    this.#armed ||= !outdated;
    for (const item of fresh) this.#sent.set(item.key, item.at);
    this.#saveSent();
  }

  #ensureChannel() {
    this.#channel ??= createChannel({
      id: channelId,
      name: t("Reminders"),
      description: t("Classes, deadlines, presensi and new materials."),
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
