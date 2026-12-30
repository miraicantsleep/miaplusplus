import { stillOpen } from "../assignments/status";
import {
  eventTimestamp,
  miaDate,
  miaTime,
  weekdayOf,
  type AgendaEvent,
  type MiaCourse,
} from "../data";
import type { ExamItem } from "../schedule/exams";
import { translate, type Language, type Message } from "../../i18n/messages";

const minute = 60_000;
/** How long something lasts when MIA gives no end. */
const usualLength = 60 * minute;
/** A deadline is shown as the half hour that ends with it, so one at
 *  midnight stands on the day it is due by. */
const dueLength = 30 * minute;

export const dueTitle = "Due: {title}" satisfies Message;

/**
 * One event for the phone's calendar. `key` names it for good; anything else
 * may change and is then written over. The background check makes the same
 * ones in Rust (`calendar` in src-tauri/src/auth/background.rs), except
 * exams, which it leaves as they are.
 */
export type CalendarEntry = {
  key: string;
  kind: "class" | "exam" | "deadline";
  /** The timetable slot a class comes from. */
  slot?: string;
  title: string;
  start: number;
  end: number;
  location?: string;
  note: string;
};

const at = (date: string, time: string) =>
  Date.parse(`${date}T${time}:00+07:00`);

function endOf(start: number, date: string, endTime: string | undefined) {
  const end = endTime ? at(date, endTime) : start;
  return end > start ? end : start + usualLength;
}

const weekday = (date: string) =>
  (new Date(`${date}T12:00:00Z`).getUTCDay() + 6) % 7;

/**
 * Every slot MIA's timetable has now. The background check adds only classes
 * of slots the app has not seen, as the app knows better which of the known
 * ones still take place, and removes only classes whose slot is gone.
 */
export function timetableSlots(courses: MiaCourse[]): string[] {
  const slots = new Set<string>();
  for (const course of courses) {
    const name = `${course.kode_mk}|${course.kelas}`;
    for (const slot of course.jadwal_khusus) {
      const date = miaDate(slot.tanggal);
      const time = miaTime(slot.jam_mulai);
      if (date && time) slots.add(`d|${name}|${date}|${time}`);
    }
    for (const slot of course.jadwal_berulang) {
      const day = weekdayOf(slot);
      const time = miaTime(slot.jam_mulai);
      if (day >= 0 && time) slots.add(`w|${name}|${day}|${time}`);
    }
  }
  return [...slots];
}

/** Classes and exams from `from` on, one for each start of a class. */
export function classEntries(
  events: AgendaEvent[],
  exams: ExamItem[],
  from: number,
): CalendarEntry[] {
  const entries = new Map<string, CalendarEntry>();
  for (const event of events) {
    const start = eventTimestamp(event);
    if (event.kind !== "class" || start < from) continue;
    const name = `${event.courseCode}|${event.classLetter}`;
    const key = `class|${name}|${event.date}|${event.time}`;
    if (entries.has(key)) continue;
    entries.set(key, {
      key,
      kind: "class",
      slot: event.id.includes("-dated-")
        ? `d|${name}|${event.date}|${event.time}`
        : `w|${name}|${weekday(event.date)}|${event.time}`,
      title: event.title,
      start,
      end: endOf(start, event.date, event.endTime),
      location: event.location,
      note: event.courseCode ?? "",
    });
  }
  for (const exam of exams) {
    const start = at(exam.date, exam.time);
    // Exams in Classroom are deadlines already, and a special session that
    // nothing calls an exam is a class.
    if (exam.source === "classroom" || exam.kind === "Special" || start < from)
      continue;
    const details = {
      kind: "exam",
      slot: undefined,
      title: `${exam.kind}: ${exam.course}`,
    } as const;
    const held = [...entries.values()].find(
      (entry) => entry.start === start && entry.title === exam.course,
    );
    if (held) {
      entries.set(held.key, { ...held, ...details });
      continue;
    }
    const key = `exam|${exam.id}`;
    entries.set(key, {
      key,
      ...details,
      start,
      end: endOf(start, exam.date, exam.endTime),
      location: exam.location,
      note: exam.title === exam.course ? "" : exam.title,
    });
  }
  return [...entries.values()];
}

/** Work with a due date from `from` on and something still to do. */
export function deadlineEntries(
  events: AgendaEvent[],
  from: number,
  language: Language,
): CalendarEntry[] {
  return events
    .filter(
      (event) =>
        event.kind === "deadline" &&
        !event.dateless &&
        !event.undated &&
        stillOpen(event) &&
        eventTimestamp(event) >= from,
    )
    .map((event) => {
      const due = eventTimestamp(event);
      return {
        key: event.id,
        kind: "deadline",
        title: translate(language, dueTitle, { title: event.title }),
        start: due - dueLength,
        end: due,
        note: [event.course, event.url].filter(Boolean).join("\n"),
      };
    });
}

/** What the student chose, as saved on this phone. */
export type CalendarPrefs = {
  /** The calendar the events go to; null while this is off. */
  calendar: { id: string; name: string } | null;
  deadlines: boolean;
  /** Whether the calendar itself reminds, next to MIA++'s notifications. */
  alerts: boolean;
};

export function savedCalendarPrefs(saved: unknown): CalendarPrefs {
  const { calendar, deadlines, alerts } = (saved ?? {}) as {
    calendar?: { id?: unknown; name?: unknown } | null;
    deadlines?: unknown;
    alerts?: unknown;
  };
  return {
    calendar:
      typeof calendar?.id === "string" && typeof calendar.name === "string"
        ? { id: calendar.id, name: calendar.name }
        : null,
    deadlines: deadlines !== false,
    alerts: alerts !== false,
  };
}
