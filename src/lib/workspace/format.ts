import {
  addDays,
  daysBetween,
  eventTimestamp,
  formatDay,
  formatJakartaTime,
  jakartaToday,
  type AgendaEvent,
} from "./data";
import { translate, type Language, type Message } from "../i18n/messages";
import { stillOpen } from "./assignments/status";

const minute = 60_000;

/** "in 42 min", "in 3 h", "in 2 days", "42 min ago", "now". */
export function relativeTime(
  target: number,
  now: number,
  language: Language = "en",
  style: "relative" | "remaining" = "relative",
): string {
  const delta = target - now;
  // Round once to whole minutes, then pick the unit, so the boundary reads
  // "1 h" rather than "60 min"; anything under a day stays in hours.
  const total = Math.round(Math.abs(delta) / minute);
  if (total < 1) return translate(language, "now");
  let duration: string;
  if (total < 60)
    duration = translate(language, "{count} min", { count: total });
  else if (total < 24 * 60) {
    const hours = Math.floor(total / 60);
    const minutes = total % 60;
    const rounded = Math.round(total / 60);
    // Under a day stays in hours, so "Today, 23:59" never reads "in 1 day".
    duration =
      hours < 4 && minutes >= 5
        ? formatMinutes(hours * 60 + minutes, language)
        : translate(language, "{count} h", { count: Math.min(rounded, 24) });
  } else {
    // By the calendar, as "Tomorrow" counts, not by how many hours it is.
    const [from, to] = [now, target].map((at) => jakartaToday(new Date(at)));
    // A day at least: what rounds up to 24 hours can stay within one date.
    const days = Math.max(1, Math.abs(daysBetween(from, to)));
    duration = translate(
      language,
      days === 1 ? "{count} day" : "{count} days",
      { count: days },
    );
  }
  if (style === "remaining")
    return translate(language, "{value1} left", { value1: duration });
  return translate(language, delta > 0 ? "in {duration}" : "{duration} ago", {
    duration,
  });
}

/**
 * How long ago something was read or posted. The clock on screen ticks once a
 * minute, so what happened since its last tick is "just now", never "in
 * 1 min".
 */
export function timeAgo(
  at: number,
  now: number,
  language: Language = "en",
): string {
  return now - at < minute / 2
    ? translate(language, "just now")
    : relativeTime(at, now, language);
}

/** When data was read: "08:15", or "Thu 3 Dec, 21:40" on an earlier day. */
export function readAt(
  at: number,
  today: string,
  language: Language = "en",
): string {
  const time = formatJakartaTime(new Date(at));
  const date = jakartaToday(new Date(at));
  return date === today ? time : `${shortDay(date, language)}, ${time}`;
}

function shortDay(date: string, language: Language): string {
  return formatDay(
    date,
    { weekday: "short", day: "numeric", month: "short" },
    language === "id" ? "id-ID" : "en-GB",
  );
}

/** "Today", "Tomorrow", "Yesterday", or "Thu 3 Dec". */
export function dayLabel(
  date: string,
  today: string,
  language: Language = "en",
): string {
  if (date === today) return translate(language, "Today");
  if (date === addDays(today, 1)) return translate(language, "Tomorrow");
  if (date === addDays(today, -1)) return translate(language, "Yesterday");
  return shortDay(date, language);
}

export const longDate = {
  weekday: "long",
  day: "numeric",
  month: "long",
} as const;

/** "2 h 30 min" between two "HH:MM" times. */
export function duration(
  start: string,
  end?: string,
  language: Language = "en",
): string {
  return end ? formatMinutes(minutesBetween(start, end), language) : "";
}

/** Minutes from one HH:MM time to a later one on the same day. */
export function minutesBetween(start: string, end: string): number {
  const [h1, m1] = start.split(":").map(Number);
  const [h2, m2] = end.split(":").map(Number);
  return h2 * 60 + m2 - (h1 * 60 + m1);
}

/** "2 h 30 min", "45 min" or "3 h"; empty for no time. */
export function formatMinutes(
  total: number,
  language: Language = "en",
): string {
  if (!(total > 0)) return "";
  const hours = Math.floor(total / 60);
  const minutes = total % 60;
  return [
    hours && translate(language, "{count} h", { count: hours }),
    minutes && translate(language, "{count} min", { count: minutes }),
  ]
    .filter(Boolean)
    .join(" ");
}

/** "2 classes (4 h 10 min) · 1 deadline": what a day asks of the student.
 *  Work that is handed in no longer counts. */
export function dayLoad(
  events: AgendaEvent[],
  language: Language = "en",
): string {
  const classes = events.filter((event) => event.kind === "class");
  const due = events.filter(
    (event) => event.kind === "deadline" && stillOpen(event),
  );
  const time = formatMinutes(
    classes.reduce(
      (sum, { time, endTime }) =>
        sum + (endTime ? Math.max(0, minutesBetween(time, endTime)) : 0),
      0,
    ),
    language,
  );
  const count = (n: number, one: Message, many: Message) =>
    `${n} ${translate(language, n === 1 ? one : many)}`;
  return [
    classes.length &&
      count(classes.length, "class", "classes") + (time && ` (${time})`),
    due.length && count(due.length, "deadline", "deadlines"),
  ]
    .filter(Boolean)
    .join(" · ");
}

export function endTimestamp(event: AgendaEvent): number {
  if (!event.endTime) return eventTimestamp(event);
  return Date.parse(`${event.date}T${event.endTime}:00+07:00`);
}

/** Whether the item still asks something of the student: a class that is not
 *  over, or an open deadline. Whatever is called next is picked from these. */
export function isAhead(event: AgendaEvent, now: number): boolean {
  return event.kind === "class"
    ? endTimestamp(event) > now
    : eventTimestamp(event) > now && stillOpen(event);
}

/** Where a schedule item stands relative to now. */
export type Standing = "done" | "now" | "next" | "later";

export function standing(
  event: AgendaEvent,
  now: number,
  next: AgendaEvent | undefined,
): Standing {
  const start = eventTimestamp(event);
  const end = event.kind === "class" ? endTimestamp(event) : start;
  if (end < now) return "done";
  if (event.kind === "class" && start <= now) return "now";
  return next?.id === event.id ? "next" : "later";
}

/** "Due 23:59", "12:00–14:40". */
export function timeRange(
  event: AgendaEvent,
  language: Language = "en",
): string {
  if (event.kind === "deadline")
    return translate(language, "Due {value1}", { value1: event.time });
  return event.endTime ? `${event.time}–${event.endTime}` : event.time;
}

/** The course an item belongs to: a class's title, a deadline's course. */
export function courseOf(event: AgendaEvent): string {
  return (
    event.courseIdentity ||
    (event.kind === "class" ? event.title : event.course || event.title)
  );
}
