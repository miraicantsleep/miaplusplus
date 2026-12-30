import { activityLabels, stillOpen } from "../assignments/status";
import { eventTimestamp, formatJakartaTime, type AgendaEvent } from "../data";
import { relativeTime } from "../format";
import type {
  ClassroomMaterials,
  CourseMaterials,
  Material,
} from "../materials/materials";
import { liveTitle, openForCheckIn, type LiveClass } from "../presensi/checkin";
import { translate, type Language, type Message } from "../../i18n/messages";

const minute = 60_000;
const hour = 60 * minute;

/** How long before a class starts to remind the student. The alerts in the
 *  phone's calendar (PhoneCalendar.kt) come at these times too. */
export const classLead = 30 * minute;
/** Reminders before a deadline, nearest first. */
export const deadlineLeads = [hour, 24 * hour] as const;
/** How far ahead Android schedules reminders; reopening the app renews them. */
export const scheduleHorizon = 7 * 24 * hour;

/**
 * How often to check Classroom for newly posted materials in the background.
 * Well above Rust's 10-minute course-state cache and aligned with
 * `FORUM_MAX_AGE` (30 min), keeping ITS Classroom load light while staying
 * timely in the system tray.
 */
export const materialPollInterval = 30 * minute;

/**
 * What reminders and new-material notices say. Android's background check is
 * handed the same templates (see background.ts), so both read alike.
 */
export const noticeText = {
  classTitle: "{title} starts at {time}",
  classRoom: "Room {room}, {course}.",
  deadlineTitle: "{activity} due {when}",
  deadlineBody: "{title}, {course}. Due at {time} WIB.",
  materialOne: "New material in {course}",
  materialMany: "{count} new materials in {course}",
  two: "{first} and {second}",
  more: "{first} and {rest} more",
} as const satisfies Record<string, Message>;

export type NotifyPrefs = {
  classes: boolean;
  deadlines: boolean;
  materials: boolean;
};
/** The preferences that decide class and deadline reminders. */
export type ReminderPrefs = Pick<NotifyPrefs, "classes" | "deadlines">;
/** `background`: Android checks for changes every few hours while closed. */
export type SavedPrefs = NotifyPrefs & {
  enabled: boolean;
  background: boolean;
};

export type Notice = {
  key: string;
  /** When the event starts or is due, to prune old keys later. */
  at: number;
  title: string;
  body: string;
};

export type PlannedNotice = Notice & {
  /** When the reminder should appear. */
  fireAt: number;
  /** A stable 31-bit id, as Android notification ids are integers. */
  id: number;
};

/** Recurring classes reuse their id every week, so the time is part of it. */
export function noticeKey(event: AgendaEvent, lead: number): string {
  return `${event.id}@${eventTimestamp(event)}#${lead}`;
}

/**
 * Whether a reminder went out already. Android is handed next week's classes
 * ahead of time, and their ids end in "-1" until that week begins (see
 * `classEvents`), so a class is also looked up under the id it had then.
 */
function wasSent(key: string, sent: ReadonlySet<string>): boolean {
  return sent.has(key) || sent.has(key.replace(/(-recurring-\d+)@/, "$1-1@"));
}

/** FNV-1a, folded to a positive 31-bit integer. */
export function noticeId(key: string): number {
  let hash = 0x811c9dc5;
  for (let index = 0; index < key.length; index++) {
    hash ^= key.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193);
  }
  return hash >>> 1 || 1;
}

/** The reminder times an event can have, nearest to the event first. */
function leadsFor(event: AgendaEvent, prefs: ReminderPrefs): readonly number[] {
  if (event.kind === "class") return prefs.classes ? [classLead] : [];
  if (!prefs.deadlines || event.undated || !stillOpen(event)) return [];
  return deadlineLeads;
}

/** The notice for an event, worded as of `now`. */
function notice(
  event: AgendaEvent,
  at: number,
  lead: number,
  now: number,
  language: Language,
): Notice {
  const key = noticeKey(event, lead);
  if (event.kind === "class")
    return {
      key,
      at,
      title: translate(language, noticeText.classTitle, {
        title: event.title,
        time: event.time,
      }),
      body: event.location
        ? translate(language, noticeText.classRoom, {
            room: event.location,
            course: event.course,
          })
        : `${event.course}.`,
    };
  const activity = translate(
    language,
    activityLabels[event.activity ?? "other"],
  );
  return {
    key,
    at,
    title: translate(language, noticeText.deadlineTitle, {
      activity,
      when: relativeTime(at, now, language),
    }),
    body: translate(language, noticeText.deadlineBody, {
      title: event.title,
      course: event.course,
      time: event.time,
    }),
  };
}

/**
 * What a notification shows. Android cuts `body` to one line; given again as
 * `largeBody`, all of it shows once expanded. Desktops ignore `largeBody`.
 */
export function notificationText({ title, body }: Notice) {
  return { title, body, largeBody: body };
}

/**
 * The reminders that are due now and not yet sent. A deadline only gets
 * its nearest reached reminder, so opening the app 30 minutes before it is
 * due sends one notice rather than both.
 */
export function dueNotices(
  events: AgendaEvent[],
  now: number,
  sent: ReadonlySet<string>,
  prefs: NotifyPrefs,
  language: Language = "en",
): Notice[] {
  const notices: Notice[] = [];
  for (const event of events) {
    const at = eventTimestamp(event);
    if (!Number.isFinite(at) || at <= now) continue;
    const lead = leadsFor(event, prefs).find((lead) => at - lead <= now);
    if (lead === undefined || wasSent(noticeKey(event, lead), sent)) continue;
    notices.push(notice(event, at, lead, now, language));
  }
  return notices;
}

/** How long before a class ends to remind a student who has not checked in. */
export const checkInLastCall = 30 * minute;

/**
 * Reminders while Presensi waits for the student's code: one when check-in
 * opens, and a last call when the class has 30 minutes left. Opening the
 * app inside those 30 minutes sends only the last call. Nothing follows it,
 * though MIA can report the meeting as running after the class.
 */
export function checkInNotices(
  live: LiveClass | null | undefined,
  endsAt: number | undefined,
  now: number,
  sent: ReadonlySet<string>,
  prefs: NotifyPrefs,
  language: Language = "en",
): Notice[] {
  if (!prefs.classes || !live || !openForCheckIn(live)) return [];
  const lastCall = `checkin-last-${live.id_tm_kuliah}`;
  if (sent.has(lastCall)) return [];
  const course = liveTitle(live, language, true);
  const known = endsAt !== undefined && Number.isFinite(endsAt);
  if (known && now >= endsAt) return [];
  if (known && now >= endsAt - checkInLastCall)
    return [
      {
        key: lastCall,
        at: endsAt,
        title: translate(language, "Presensi still waiting: {course}", {
          course,
        }),
        body: translate(
          language,
          "You haven't checked in. Class ends at {time}.",
          { time: formatJakartaTime(new Date(endsAt)) },
        ),
      },
    ];
  const key = `checkin-${live.id_tm_kuliah}`;
  if (sent.has(key)) return [];
  return [
    {
      key,
      // Kept for a few hours, then pruned like any other reminder.
      at: known ? endsAt : now + 4 * hour,
      title: translate(language, "Check in to {course}", { course }),
      body: translate(
        language,
        "Presensi is open. Enter the code from your lecturer in MIA++.",
      ),
    },
  ];
}

/**
 * Every reminder that should appear later, within `horizon`, for the OS to
 * deliver while the app is closed. Reminders already due are left to
 * {@link dueNotices}.
 */
export function plannedNotices(
  events: AgendaEvent[],
  now: number,
  prefs: ReminderPrefs,
  language: Language = "en",
  horizon = scheduleHorizon,
): PlannedNotice[] {
  const planned: PlannedNotice[] = [];
  for (const event of events) {
    const at = eventTimestamp(event);
    if (!Number.isFinite(at) || at <= now) continue;
    for (const lead of leadsFor(event, prefs)) {
      const fireAt = at - lead;
      if (fireAt <= now || fireAt > now + horizon) continue;
      const item = notice(event, at, lead, fireAt, language);
      planned.push({ ...item, fireAt, id: noticeId(item.key) });
    }
  }
  return planned.sort((a, b) => a.fireAt - b.fireAt);
}

/**
 * The planned reminders to hand Android. Once a session has armed them,
 * only those Android does not hold yet. The first plan of a session arms
 * all of them again: the plugin's saved list (`waiting`) outlives the alarms
 * themselves, since a force stop clears the alarms but not the list, and
 * only Android 15 and newer re-arm them when the app returns. Arming an id
 * that is already armed replaces it rather than doubling it.
 *
 * `sent` comes with a plan from outdated data. A reminder in it that Android
 * no longer holds was dropped by a background check, which had newer data,
 * so it stays away.
 */
export function remindersToArm(
  planned: readonly PlannedNotice[],
  waiting: Iterable<number>,
  armed: boolean,
  sent?: ReadonlySet<string>,
): PlannedNotice[] {
  const held = new Set(waiting);
  return planned.filter((item) =>
    held.has(item.id) ? !armed : !sent || !wasSent(item.key, sent),
  );
}

/** All unique material module ids present in a Classroom materials snapshot. */
export function materialIds(
  data: ClassroomMaterials | null | undefined,
): number[] {
  if (!data) return [];
  const ids = new Set<number>();
  for (const course of data.courses) {
    for (const section of course.sections) {
      for (const material of section.materials) ids.add(material.id);
    }
  }
  return [...ids];
}

/**
 * Notices for Classroom materials that were not in the last seen baseline.
 * Groups multiple newly posted items in the same course into one notification
 * so a lecturer uploading a batch of slides or group files never floods the OS.
 */
export function newMaterialNotices(
  data: ClassroomMaterials | null | undefined,
  seen: ReadonlySet<number>,
  now: number,
  sent: ReadonlySet<string>,
  prefs: NotifyPrefs,
  options: {
    language?: Language;
    courseName?: (course: CourseMaterials) => string;
  } = {},
): Notice[] {
  if (!prefs.materials || !data) return [];
  const language = options.language ?? "en";
  const labelCourse =
    options.courseName ?? ((course: CourseMaterials) => course.name);
  const notices: Notice[] = [];
  for (const course of data.courses) {
    const fresh: Material[] = [];
    const added = new Set<number>();
    for (const section of course.sections) {
      for (const material of section.materials) {
        if (seen.has(material.id) || added.has(material.id)) continue;
        added.add(material.id);
        fresh.push(material);
      }
    }
    if (!fresh.length) continue;
    const ids = fresh.map((item) => item.id).sort((a, b) => a - b);
    const key = `material-${course.id}-${ids.join(",")}`;
    if (sent.has(key)) continue;
    const name = labelCourse(course);
    if (fresh.length === 1) {
      notices.push({
        key,
        at: now,
        title: translate(language, noticeText.materialOne, {
          course: name,
        }),
        body: fresh[0].name,
      });
      continue;
    }
    const body =
      fresh.length === 2
        ? translate(language, noticeText.two, {
            first: fresh[0].name,
            second: fresh[1].name,
          })
        : translate(language, noticeText.more, {
            first: fresh[0].name,
            rest: fresh.length - 1,
          });
    notices.push({
      key,
      at: now,
      title: translate(language, noticeText.materialMany, {
        count: fresh.length,
        course: name,
      }),
      body,
    });
  }
  return notices;
}

/** The switches as saved. Each is on until the student turns it off. */
export function savedPrefs(saved: unknown): SavedPrefs {
  const prefs: SavedPrefs = {
    enabled: true,
    classes: true,
    deadlines: true,
    materials: true,
    background: true,
  };
  const found: Partial<Record<keyof SavedPrefs, unknown>> = saved ?? {};
  for (const name of Object.keys(prefs) as (keyof SavedPrefs)[]) {
    const value = found[name];
    if (typeof value === "boolean") prefs[name] = value;
  }
  return prefs;
}

/** Sent keys are kept this long after their event, then dropped. */
const keepFor = 2 * 24 * hour;

/**
 * Sent reminder keys, with when their event happens, minus expired ones: from
 * this device's storage, or as Android's background check reports them.
 */
export function savedSent(saved: unknown, now: number): Map<string, number> {
  const sent = new Map<string, number>();
  for (const [key, at] of Object.entries(saved ?? {}))
    if (typeof at === "number" && at + keepFor > now) sent.set(key, at);
  return sent;
}

/** Seen material module ids per signed-in username, from the same two places. */
export function savedMaterialIds(saved: unknown): Map<string, Set<number>> {
  const seen = new Map<string, Set<number>>();
  for (const [user, ids] of Object.entries(saved ?? {}))
    if (Array.isArray(ids))
      seen.set(user, new Set(ids.filter((id) => Number.isFinite(id))));
  return seen;
}
