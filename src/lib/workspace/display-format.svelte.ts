import { locale } from "$lib/i18n/locale.svelte";
import { formatDay as formatDate, type AgendaEvent } from "./data";
import * as format from "./format";

export {
  courseOf,
  endTimestamp,
  isAhead,
  longDate,
  minutesBetween,
  standing,
  type Standing,
} from "./format";

export function formatDay(date: string, options: Intl.DateTimeFormatOptions) {
  return formatDate(date, options, locale.tag);
}

export function dayLabel(date: string, today: string) {
  return format.dayLabel(date, today, locale.language);
}

export function relativeTime(target: number, now: number) {
  return format.relativeTime(target, now, locale.language);
}

export function timeAgo(at: number, now: number) {
  return format.timeAgo(at, now, locale.language);
}

export function readAt(at: number, today: string) {
  return format.readAt(at, today, locale.language);
}

export function timeLeft(target: number, now: number) {
  return format.relativeTime(target, now, locale.language, "remaining");
}

export function duration(start: string, end?: string) {
  return format.duration(start, end, locale.language);
}

export function formatMinutes(total: number) {
  return format.formatMinutes(total, locale.language);
}

export function dayLoad(events: AgendaEvent[]) {
  return format.dayLoad(events, locale.language);
}

export function timeRange(event: AgendaEvent) {
  return format.timeRange(event, locale.language);
}
