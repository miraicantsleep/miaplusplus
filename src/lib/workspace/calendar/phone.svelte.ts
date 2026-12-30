import { invoke } from "@tauri-apps/api/core";
import { toast } from "svelte-sonner";
import { t } from "$lib/i18n/locale.svelte";
import { android } from "$lib/platform";
import {
  savedCalendarPrefs,
  type CalendarEntry,
  type CalendarPrefs,
} from "./entries";

const prefsKey = "mia-phone-calendar";

/** A calendar on this phone that MIA++ may write to. */
export type PhoneCalendar = { id: string; name: string; account: string };

/** What should be in the calendar. `null` leaves that part as it is, when it
 *  could not be read. */
export type CalendarPlan = {
  user: string;
  /** Anything that began before this stays as it is. */
  from: number;
  classes: CalendarEntry[] | null;
  slots: string[];
  deadlines: CalendarEntry[] | null;
  /** Whether the calendar alerts, at the times PhoneCalendar.kt has. */
  alerts: boolean;
};

/**
 * Classes, exams and deadlines in one of the phone's own calendars. Android
 * syncs that calendar with its account, so MIA++ signs in to nothing. The
 * Android side (PhoneCalendar.kt) changes only events it added itself.
 */
class CalendarSync {
  prefs = $state<CalendarPrefs>(savedCalendarPrefs(null));
  /** The calendars to choose from, once the student allowed reading them. */
  choices = $state.raw<PhoneCalendar[] | null>(null);
  busy = $state(false);
  error = $state("");
  #loaded = false;
  #last = "";
  /** One change to the calendar at a time, in the order they were asked. */
  #queue: Promise<unknown> = Promise.resolve();

  load() {
    if (this.#loaded || !android) return;
    this.#loaded = true;
    try {
      this.prefs = savedCalendarPrefs(
        JSON.parse(localStorage.getItem(prefsKey) ?? "null"),
      );
    } catch {
      // Damaged or unavailable: off, as at first.
    }
  }

  /** Asks for access if needed, then reads which calendars there are. */
  async connect() {
    this.error = "";
    this.busy = true;
    try {
      this.choices = await invoke<PhoneCalendar[] | null>(
        "android_calendar_list",
      );
      if (!this.choices)
        this.error = t(
          "MIA++ may not use your calendar. Allow it in Settings › Apps › MIA++ › Permissions, then try again.",
        );
      else if (!this.choices.length)
        this.error = t(
          "This phone has no calendar to write to. Add an account in the phone's settings, then try again.",
        );
    } catch {
      this.error = t("Could not read your calendars. Try again.");
    } finally {
      this.busy = false;
    }
  }

  async choose({ id, name }: PhoneCalendar) {
    if (this.prefs.calendar?.id === id) return;
    if (this.prefs.calendar && !(await this.#empty())) return;
    this.#save({ ...this.prefs, calendar: { id, name } });
  }

  setDeadlines(deadlines: boolean) {
    this.#save({ ...this.prefs, deadlines });
  }

  setAlerts(alerts: boolean) {
    this.#save({ ...this.prefs, alerts });
  }

  /** Takes every MIA++ event out of the calendar again. */
  async turnOff() {
    if (await this.#empty()) this.#save({ ...this.prefs, calendar: null });
  }

  /** Signed out: nothing of this account stays in the calendar. */
  forget() {
    if (!android) return;
    this.load();
    if (!this.prefs.calendar) return;
    this.#save({ ...this.prefs, calendar: null });
    void this.#run(() => invoke("android_calendar_clear")).catch(() => {});
  }

  /** Brings the calendar up to date with the plan. */
  async sync(plan: CalendarPlan) {
    const calendar = this.prefs.calendar?.id;
    if (!calendar) return;
    const asked = JSON.stringify({ calendar, plan });
    if (asked === this.#last) return;
    this.#last = asked;
    try {
      const state = await this.#run(() =>
        this.prefs.calendar?.id === calendar
          ? invoke<"ok" | "denied" | "gone">("android_calendar_sync", {
              calendar,
              plan,
            })
          : Promise.resolve("ok" as const),
      );
      if (state === "ok" || this.prefs.calendar?.id !== calendar) return;
      this.#save({ ...this.prefs, calendar: null });
      toast.error(
        state === "denied"
          ? t("MIA++ may no longer use your calendar, so it stopped.")
          : t("The calendar MIA++ wrote to is gone. Choose another one."),
      );
    } catch {
      // The next plan tries again.
      if (this.#last === asked) this.#last = "";
    }
  }

  async #empty() {
    this.error = "";
    this.busy = true;
    try {
      await this.#run(() => invoke("android_calendar_clear"));
      return true;
    } catch {
      this.error = t("Could not change your calendar. Try again.");
      return false;
    } finally {
      this.busy = false;
    }
  }

  #run<T>(step: () => Promise<T>): Promise<T> {
    const run = this.#queue.then(step);
    this.#queue = run.catch(() => {});
    return run;
  }

  #save(prefs: CalendarPrefs) {
    this.prefs = prefs;
    this.#last = "";
    try {
      localStorage.setItem(prefsKey, JSON.stringify(prefs));
    } catch {
      // Holds for this session only.
    }
  }
}

export const phoneCalendar = new CalendarSync();
