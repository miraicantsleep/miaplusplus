import { jakartaToday } from "./data";

const minute = 60_000;

/** How old data may be when the app comes back into view. */
const returnAge = 30 * minute;
/** How old classes and deadlines may get in a desktop window left alone. */
const idleAge = 60 * minute;
/** How often a desktop window looks at that age. */
export const idleCheck = 10 * minute;
/** The least time between two tries of a read nobody asked for. */
const retryGap = minute;

/** When a source was last read whole, and when a read last started. */
export type ReadTimes = { updatedAt: number | null; triedAt: number | null };

/** The time a source's age counts from. One that never loaded counts from its
 *  last try; one that was never asked for has no age. */
const readAt = (source: ReadTimes) => source.updatedAt ?? source.triedAt;

/** Leaves a source alone just after a try, so a service that is down is not
 *  asked again every time the window gets focus. */
export function mayTry({ triedAt }: ReadTimes, now: number): boolean {
  return triedAt === null || now - triedAt > retryGap;
}

function olderThan(source: ReadTimes, age: number, now: number): boolean {
  const at = readAt(source);
  return at !== null && now - at > age && mayTry(source, now);
}

function fromEarlierDay(source: ReadTimes, now: number): boolean {
  const at = readAt(source);
  return (
    at !== null &&
    jakartaToday(new Date(at)) < jakartaToday(new Date(now)) &&
    mayTry(source, now)
  );
}

/**
 * What to read again when the app comes back into view. The teaching week
 * also turns over at midnight. Attendance costs three requests per class and
 * changes only when a class is held, so it is read once a day at most.
 */
export function dueOnReturn(
  sources: Record<
    "classroom" | "timetable" | "materials" | "week" | "attendance",
    ReadTimes
  >,
  now: number,
) {
  return {
    classroom: olderThan(sources.classroom, returnAge, now),
    timetable: olderThan(sources.timetable, returnAge, now),
    materials: olderThan(sources.materials, returnAge, now),
    week:
      olderThan(sources.week, returnAge, now) ||
      fromEarlierDay(sources.week, now),
    attendance: fromEarlierDay(sources.attendance, now),
  };
}

/** What to read again in a desktop window nobody has come back to. */
export function dueWhileIdle(
  sources: Record<"classroom" | "timetable", ReadTimes>,
  now: number,
) {
  return {
    classroom: olderThan(sources.classroom, idleAge, now),
    timetable: olderThan(sources.timetable, idleAge, now),
  };
}

/**
 * Whether a source still shows the last session's snapshot with its first
 * live answer on the way. A failed read ends the wait: the snapshot is then
 * the best there is.
 */
export function awaitsLive(source: {
  cached: boolean;
  error: string;
}): boolean {
  return source.cached && !source.error;
}

/**
 * Whether something newer than a source shows is on its way: its service is
 * still connecting, or the source is being read or about to be.
 */
export function awaitsNewer(
  state: string | undefined,
  source: { loading: boolean; cached: boolean; error: string },
): boolean {
  if (state !== "connected") return state === "checking";
  return source.loading || awaitsLive(source);
}
