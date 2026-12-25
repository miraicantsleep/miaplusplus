import { eventTimestamp, type AgendaEvent } from "../data";
import { isAhead } from "../format";

export type Overview = {
  /** The one thing to know first: what is on, or what comes next. */
  lead?: {
    event: AgendaEvent;
    /** `later` is a class on another day, once today has nothing left. */
    state: "now" | "next" | "later";
  };
  /** The day to show: today, or on an empty day the next one with a class. */
  day: string;
  /** Everything on that day, what is over included. */
  items: AgendaEvent[];
};

/**
 * Which day Today is about, and what leads it. `events` is sorted by start
 * time. A class that is on now always leads; otherwise the soonest class or
 * open deadline today does; otherwise the next class, on whichever day.
 */
export function overview(
  events: AgendaEvent[],
  today: string,
  now: number,
): Overview {
  const on = (day: string) => events.filter((event) => event.date === day);
  const items = on(today);
  const left = items.filter((event) => isAhead(event, now));
  const running = left.find(
    (event) => event.kind === "class" && eventTimestamp(event) <= now,
  );
  const first = running ?? left[0];
  if (first)
    return {
      lead: { event: first, state: running ? "now" : "next" },
      day: today,
      items,
    };
  const later = events.find(
    (event) => event.kind === "class" && event.date > today,
  );
  if (!later) return { day: today, items };
  const lead = { event: later, state: "later" } as const;
  return items.length
    ? { lead, day: today, items }
    : { lead, day: later.date, items: on(later.date) };
}
