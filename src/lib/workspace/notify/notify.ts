import { activityLabels, stillOpen } from "../assignments/status";
import { eventTimestamp, type AgendaEvent } from "../data";
import { relativeTime } from "../format";

const minute = 60_000;
const hour = 60 * minute;

/** How long before a class starts to remind the student. */
export const classLead = 15 * minute;
/** Reminders before a deadline, nearest first. */
export const deadlineLeads = [hour, 24 * hour] as const;
/** How far ahead Android schedules reminders; reopening the app renews them. */
export const scheduleHorizon = 7 * 24 * hour;

export type NotifyPrefs = { classes: boolean; deadlines: boolean };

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
function leadsFor(event: AgendaEvent, prefs: NotifyPrefs): readonly number[] {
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
): Notice {
  const key = noticeKey(event, lead);
  if (event.kind === "class")
    return {
      key,
      at,
      title: `${event.title} starts at ${event.time}`,
      body: event.location
        ? `Room ${event.location}, ${event.course}.`
        : `${event.course}.`,
    };
  const label = activityLabels[event.activity ?? "other"];
  return {
    key,
    at,
    title: `${label} due ${relativeTime(at, now)}`,
    body: `${event.title}, ${event.course}. Due at ${event.time} WIB.`,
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
): Notice[] {
  const notices: Notice[] = [];
  for (const event of events) {
    const at = eventTimestamp(event);
    if (!Number.isFinite(at) || at <= now) continue;
    const lead = leadsFor(event, prefs).find((lead) => at - lead <= now);
    if (lead === undefined || sent.has(noticeKey(event, lead))) continue;
    notices.push(notice(event, at, lead, now));
  }
  return notices;
}

/**
 * Every reminder that should appear later, within `horizon`, for the OS to
 * deliver while the app is closed. Reminders already due are left to
 * {@link dueNotices}.
 */
export function plannedNotices(
  events: AgendaEvent[],
  now: number,
  prefs: NotifyPrefs,
  horizon = scheduleHorizon,
): PlannedNotice[] {
  const planned: PlannedNotice[] = [];
  for (const event of events) {
    const at = eventTimestamp(event);
    if (!Number.isFinite(at) || at <= now) continue;
    for (const lead of leadsFor(event, prefs)) {
      const fireAt = at - lead;
      if (fireAt <= now || fireAt > now + horizon) continue;
      const item = notice(event, at, lead, fireAt);
      planned.push({ ...item, fireAt, id: noticeId(item.key) });
    }
  }
  return planned.sort((a, b) => a.fireAt - b.fireAt);
}
