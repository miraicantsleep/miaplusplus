import { activityLabels, stillOpen } from "../assignments/status";
import { eventTimestamp, formatJakartaTime, type AgendaEvent } from "../data";
import { relativeTime } from "../format";
import type {
  ClassroomMaterials,
  CourseMaterials,
  Material,
} from "../materials/materials";
import { liveTitle, openForCheckIn, type LiveClass } from "../presensi/checkin";
import { translate, type Language } from "../../i18n/messages";

const minute = 60_000;
const hour = 60 * minute;

/** How long before a class starts to remind the student. */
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

export type NotifyPrefs = {
  classes: boolean;
  deadlines: boolean;
  materials: boolean;
};
/** The preferences that decide class and deadline reminders. */
export type ReminderPrefs = Pick<NotifyPrefs, "classes" | "deadlines">;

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
      title: translate(language, "{title} starts at {time}", {
        title: event.title,
        time: event.time,
      }),
      body: event.location
        ? translate(language, "Room {room}, {course}.", {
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
    title: translate(language, "{activity} due {when}", {
      activity,
      when: relativeTime(at, now, language),
    }),
    body: translate(language, "{title}, {course}. Due at {time} WIB.", {
      title: event.title,
      course: event.course,
      time: event.time,
    }),
  };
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
    if (lead === undefined || sent.has(noticeKey(event, lead))) continue;
    notices.push(notice(event, at, lead, now, language));
  }
  return notices;
}

/** How long before a class ends to remind a student who has not checked in. */
export const checkInLastCall = 30 * minute;

/**
 * Reminders while Presensi waits for the student's code: one when check-in
 * opens, and a last call when the class has 30 minutes left. Opening the
 * app inside those 30 minutes sends only the last call.
 */
export function checkInNotices(
  live: LiveClass | null | undefined,
  endsAt: number | undefined,
  now: number,
  sent: ReadonlySet<string>,
  prefs: NotifyPrefs,
  language?: Language,
): Notice[] {
  if (!prefs.classes || !live || !openForCheckIn(live)) return [];
  const course = liveTitle(live, language, language !== undefined);
  const known = endsAt !== undefined && Number.isFinite(endsAt);
  if (known && now >= endsAt) return [];
  if (known && now >= endsAt - checkInLastCall) {
    const key = `checkin-last-${live.id_tm_kuliah}`;
    if (sent.has(key)) return [];
    return [
      {
        key,
        at: endsAt,
        title: translate(language ?? "en", "Presensi still waiting: {course}", {
          course,
        }),
        body: translate(
          language ?? "en",
          "You haven't checked in. Class ends at {time}.",
          { time: formatJakartaTime(new Date(endsAt)) },
        ),
      },
    ];
  }
  const key = `checkin-${live.id_tm_kuliah}`;
  if (sent.has(key)) return [];
  return [
    {
      key,
      // Kept for a few hours, then pruned like any other reminder.
      at: known ? endsAt : now + 4 * hour,
      title: translate(language ?? "en", "Check in to {course}", { course }),
      body: translate(
        language ?? "en",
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
 */
export function remindersToArm(
  planned: readonly PlannedNotice[],
  waiting: Iterable<number>,
  armed: boolean,
): PlannedNotice[] {
  if (!armed) return [...planned];
  const held = new Set(waiting);
  return planned.filter((item) => !held.has(item.id));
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
        title: translate(language, "New material in {course}", {
          course: name,
        }),
        body: fresh[0].name,
      });
      continue;
    }
    const body =
      fresh.length === 2
        ? translate(language, "{first} and {second}", {
            first: fresh[0].name,
            second: fresh[1].name,
          })
        : translate(language, "{first} and {rest} more", {
            first: fresh[0].name,
            rest: fresh.length - 1,
          });
    notices.push({
      key,
      at: now,
      title: translate(language, "{count} new materials in {course}", {
        count: fresh.length,
        course: name,
      }),
      body,
    });
  }
  return notices;
}
