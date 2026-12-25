import {
  addDays,
  formatDay,
  minutesOf,
  mondayOf,
  type AgendaEvent,
} from "../data";
import type { ScheduleView } from "../workspace.svelte";
import type { ExamItem } from "./exams";

export const viewOptions = [
  { value: "timeline", label: "Timeline", keys: "L" },
  { value: "week", label: "Week", keys: "W" },
  { value: "day", label: "Day", keys: "D" },
  { value: "month", label: "Month", keys: "M" },
  { value: "agenda", label: "Agenda", keys: "A" },
] as const satisfies readonly {
  value: ScheduleView;
  label: string;
  keys: string;
}[];

/** The days a view shows around the selected date: a month in whole weeks. */
export function visibleDays(view: ScheduleView, selected: string): string[] {
  if (view === "day") return [selected];
  const month = view === "month";
  const first = mondayOf(month ? `${selected.slice(0, 8)}01` : selected);
  const end = month ? step("month", selected, 1) : addDays(first, 7);
  const days: string[] = [];
  for (let day = first; day < end || days.length % 7; day = addDays(day, 1))
    days.push(day);
  return days;
}

export function step(
  view: ScheduleView,
  selected: string,
  direction: number,
): string {
  if (view === "day") return addDays(selected, direction);
  if (view === "month") {
    const date = new Date(`${selected.slice(0, 8)}01T12:00:00Z`);
    date.setUTCMonth(date.getUTCMonth() + direction);
    return date.toISOString().slice(0, 10);
  }
  return addDays(selected, direction * 7);
}

export function periodLabel(
  view: ScheduleView,
  selected: string,
  locale = "en-GB",
): string {
  if (view === "day")
    return formatDay(
      selected,
      { weekday: "long", day: "numeric", month: "short", year: "numeric" },
      locale,
    );
  if (view === "month")
    return formatDay(selected, { month: "long", year: "numeric" }, locale);
  const monday = mondayOf(selected);
  const sunday = addDays(monday, 6);
  const sameMonth = monday.slice(0, 7) === sunday.slice(0, 7);
  const start: Intl.DateTimeFormatOptions = sameMonth
    ? { day: "numeric" }
    : { day: "numeric", month: "short" };
  return `${formatDay(monday, start, locale)} – ${formatDay(sunday, { day: "numeric", month: "short", year: "numeric" }, locale)}`;
}

export const intervalName = (view: ScheduleView) =>
  view === "day" ? "day" : view === "month" ? "month" : "week";

export type Placed = {
  event: AgendaEvent;
  start: number;
  end: number;
  lane: number;
  lanes: number;
};

/** A class's name for a block with little room: without the letter of the
 *  class, which the tooltip and the event sheet still give. */
export function blockName({ title, classLetter }: AgendaEvent): string {
  const letter = classLetter && ` (${classLetter.trim()})`;
  return letter && title.endsWith(letter)
    ? title.slice(0, -letter.length)
    : title;
}

/** Minutes of a class, with a sensible length when MIA omits the end. */
export function span(event: AgendaEvent) {
  const start = minutesOf(event.time);
  const end = event.endTime ? minutesOf(event.endTime) : start + 50;
  return { start, end: Math.max(end, start + 20) };
}

/** Split overlapping classes into side-by-side lanes. */
export function lanes(events: AgendaEvent[]): Placed[] {
  const placed = events
    .map((event) => ({ event, ...span(event), lane: 0, lanes: 1 }))
    .sort((a, b) => a.start - b.start || b.end - a.end);
  let cluster: Placed[] = [];
  let clusterEnd = -1;
  const close = () => {
    const count = Math.max(1, ...cluster.map((item) => item.lane + 1));
    for (const item of cluster) item.lanes = count;
    cluster = [];
  };
  for (const item of placed) {
    if (item.start >= clusterEnd) {
      close();
      clusterEnd = -1;
    }
    const taken = new Set(
      cluster.filter((other) => other.end > item.start).map((o) => o.lane),
    );
    while (taken.has(item.lane)) item.lane++;
    cluster.push(item);
    clusterEnd = Math.max(clusterEnd, item.end);
  }
  close();
  return placed;
}

/** Whole-hour window covering every item, never smaller than 07–18. */
export function hourRange(events: AgendaEvent[], includeDeadlines: boolean) {
  let start = 7 * 60;
  let end = 18 * 60;
  for (const event of events) {
    if (event.kind === "deadline" && !includeDeadlines) continue;
    const range =
      event.kind === "class"
        ? span(event)
        : {
            start: minutesOf(event.time),
            end: minutesOf(event.time) + 1,
          };
    start = Math.min(start, Math.floor(range.start / 60) * 60);
    end = Math.max(end, Math.ceil(range.end / 60) * 60);
  }
  return { start, end: Math.min(end, 24 * 60) };
}

/** The whole hours of a range, both its ends included. */
export function hoursIn(range: { start: number; end: number }): number[] {
  return Array.from(
    { length: (range.end - range.start) / 60 + 1 },
    (_, index) => range.start / 60 + index,
  );
}

/** Deadlines of one day grouped by due time, so same-time flags share one. */
export function byTime(deadlines: AgendaEvent[]) {
  const groups = new Map<string, AgendaEvent[]>();
  for (const event of deadlines)
    groups.set(event.time, [...(groups.get(event.time) ?? []), event]);
  return [...groups].map(([time, events]) => ({ time, events }));
}

export type Flag = {
  time: string;
  /** What is due then; several share the flag. */
  events: AgendaEvent[];
  /** The minutes of the day the flag and its label take up. */
  from: number;
  to: number;
  /** The label stands before the flag where the day ends soon after it. */
  before: boolean;
  line: number;
};

/**
 * Sets a day's deadlines on a timeline, each label in a stretch of its own:
 * one that would run into another goes to the next line. `half` is half a
 * flag and `label` the label beside it, both in minutes of the scale. What
 * is due after its last hour stands `later` minutes past that.
 */
export function placeFlags(
  deadlines: AgendaEvent[],
  range: { start: number; end: number },
  half: number,
  label: (events: AgendaEvent[]) => number,
  later = 0,
): Flag[] {
  const flags: Flag[] = [];
  for (const { time, events } of byTime(deadlines)) {
    const due = minutesOf(time);
    const at = due > range.end ? range.end + later : Math.max(range.start, due);
    const reach = half + label(events);
    const before =
      at + reach > range.end + half && at - range.start > range.end - at;
    const from = Math.max(range.start - half, at - (before ? reach : half));
    const to = Math.min(
      Math.max(range.end, at) + half,
      at + (before ? half : reach),
    );
    let line = 0;
    while (
      flags.some(
        (flag) => flag.line === line && flag.from < to && from < flag.to,
      )
    )
      line++;
    flags.push({ time, events, from, to, before, line });
  }
  return flags;
}

/** Words in an exam's title that its kind already says. */
const said: Record<ExamItem["kind"], string> = {
  UTS: "uts ets ujian evaluasi tengah semester mid midterm term exam",
  UAS: "uas eas ujian evaluasi akhir semester final exam",
  Exam: "ujian exam",
  Special: "",
};

/** What an exam was announced as, where that says more than its kind and its
 *  course do: "UAS open book", but not "Evaluasi Akhir Semester". */
export function examTopic(exam: ExamItem): string {
  const words = (text: string) =>
    text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
  const known = new Set(
    words([said[exam.kind], exam.course, exam.courseIdentity ?? ""].join(" ")),
  );
  return words(exam.title).every((word) => known.has(word)) ? "" : exam.title;
}

/** How much of the top of the window stays covered once a page scrolls. */
export function stuckHeight(): number {
  let covered = 0;
  for (const bar of document.querySelectorAll<HTMLElement>(
    ".topbar, .page-toolbar",
  )) {
    const { display, position, top } = getComputedStyle(bar);
    if (display !== "none" && position === "sticky")
      covered = Math.max(covered, parseFloat(top) + bar.offsetHeight);
  }
  return covered;
}
