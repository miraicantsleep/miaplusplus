import { activityLabels } from "../assignments/status";
import { dueTitle } from "../calendar/entries";
import { relativeTime } from "../format";
import { translate, type Language } from "../../i18n/messages";
import { deadlineLeads, noticeText, type NotifyPrefs } from "./notify";

/**
 * What Android's background check needs to plan reminders the way the app
 * does (src-tauri/src/auth/background.rs): the account, the switches, and
 * the words and course names the app would use, already in the user's
 * language. It holds no session; the check restores the saved sign-in.
 */
export type BackgroundConfig = {
  user: string;
  language: Language;
  prefs: NotifyPrefs & { enabled: boolean };
  text: {
    classTitle: string;
    classRoom: string;
    deadlineTitle: string;
    deadlineBody: string;
    materialOne: string;
    materialMany: string;
    two: string;
    more: string;
    activities: Record<string, string>;
    /** How far off a deadline reads at each lead, by the lead in ms. */
    leads: Record<string, string>;
  };
  /** Classroom course names as the app shows them, where they differ. */
  courseNames: Record<string, string>;
  /** Material ids already seen, or `null` before the first quiet baseline. */
  seen: number[] | null;
  /** For the phone's calendar; `null` while the student has that off. */
  calendar: { deadlines: boolean; dueTitle: string } | null;
};

/** The names to hand over: each Classroom name the app renames. */
export function backgroundCourseNames(
  names: Iterable<string>,
  rename: (name: string) => string,
): Record<string, string> {
  const renamed: Record<string, string> = {};
  for (const name of names) {
    const shown = rename(name);
    if (shown !== name) renamed[name] = shown;
  }
  return renamed;
}

export function backgroundConfig(options: {
  user: string;
  language: Language;
  prefs: NotifyPrefs & { enabled: boolean };
  courseNames: Record<string, string>;
  seen: ReadonlySet<number> | null;
  calendar: { deadlines: boolean } | null;
}): BackgroundConfig {
  const { language } = options;
  const text = (message: Parameters<typeof translate>[1]) =>
    translate(language, message);
  return {
    user: options.user,
    language,
    prefs: { ...options.prefs },
    text: {
      classTitle: text(noticeText.classTitle),
      classRoom: text(noticeText.classRoom),
      deadlineTitle: text(noticeText.deadlineTitle),
      deadlineBody: text(noticeText.deadlineBody),
      materialOne: text(noticeText.materialOne),
      materialMany: text(noticeText.materialMany),
      two: text(noticeText.two),
      more: text(noticeText.more),
      activities: Object.fromEntries(
        Object.entries(activityLabels).map(([kind, label]) => [
          kind,
          text(label),
        ]),
      ),
      // A reminder `lead` before the deadline is worded as of that moment.
      leads: Object.fromEntries(
        deadlineLeads.map((lead) => [
          String(lead),
          relativeTime(lead, 0, language),
        ]),
      ),
    },
    courseNames: options.courseNames,
    seen: options.seen ? [...options.seen] : null,
    calendar: options.calendar && {
      deadlines: options.calendar.deadlines,
      dueTitle: text(dueTitle),
    },
  };
}
