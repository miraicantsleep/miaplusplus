import { describe, expect, it } from "vitest";
import type { AgendaEvent } from "../data";
import {
  classLead,
  dueNotices,
  noticeId,
  noticeKey,
  plannedNotices,
} from "./notify";

const minute = 60_000;
const now = Date.parse("2026-12-02T08:00:00+07:00");
const prefs = { classes: true, deadlines: true };

function at(offsetMinutes: number) {
  const date = new Date(now + offsetMinutes * minute + 7 * 60 * minute);
  const iso = date.toISOString();
  return { date: iso.slice(0, 10), time: iso.slice(11, 16) };
}

function lesson(offsetMinutes: number, id = "mia-IF1-A-recurring-0") {
  return {
    id,
    kind: "class",
    title: "Algorithms",
    course: "IF1 class A",
    location: "IF-101",
    ...at(offsetMinutes),
  } satisfies AgendaEvent;
}

function deadline(
  offsetMinutes: number,
  extra: Partial<AgendaEvent> = {},
): AgendaEvent {
  return {
    id: "cls-7",
    kind: "deadline",
    activity: "assign",
    submission: "not_submitted",
    title: "Report",
    course: "IF2",
    ...at(offsetMinutes),
    ...extra,
  };
}

describe("dueNotices", () => {
  it("reminds about a class within 15 minutes of its start only", () => {
    const [notice] = dueNotices([lesson(14)], now, new Set(), prefs);
    expect(notice.title).toBe("Algorithms starts at 08:14");
    expect(notice.body).toBe("Room IF-101, IF1 class A.");
    expect(dueNotices([lesson(16)], now, new Set(), prefs)).toEqual([]);
    expect(dueNotices([lesson(-5)], now, new Set(), prefs)).toEqual([]);
  });

  it("skips deadlines with nothing left to do or no real date", () => {
    for (const extra of [
      { submission: "submitted" },
      { submission: "nothing_to_submit" },
      { undated: true },
    ] as const)
      expect(dueNotices([deadline(30, extra)], now, new Set(), prefs)).toEqual(
        [],
      );
  });

  it("sends only the nearest reached deadline reminder", () => {
    const soon = dueNotices([deadline(30)], now, new Set(), prefs);
    expect(soon).toHaveLength(1);
    expect(soon[0].key).toBe(noticeKey(deadline(30), 60 * minute));
    expect(soon[0].title).toBe("Assignment due in 30 min");

    const tomorrow = dueNotices([deadline(20 * 60)], now, new Set(), prefs);
    expect(tomorrow[0].key).toBe(
      noticeKey(deadline(20 * 60), 24 * 60 * minute),
    );
    expect(dueNotices([deadline(25 * 60)], now, new Set(), prefs)).toEqual([]);
  });

  it("does not repeat a sent reminder", () => {
    const sent = new Set([noticeKey(lesson(10), classLead)]);
    expect(dueNotices([lesson(10)], now, sent, prefs)).toEqual([]);
  });

  it("keys each week of a recurring class separately", () => {
    expect(noticeKey(lesson(10), classLead)).not.toBe(
      noticeKey(lesson(10 + 7 * 24 * 60), classLead),
    );
  });

  it("respects the per-kind preferences", () => {
    const events = [lesson(10), deadline(30)];
    expect(
      dueNotices(events, now, new Set(), { classes: false, deadlines: true }),
    ).toHaveLength(1);
    expect(
      dueNotices(events, now, new Set(), { classes: false, deadlines: false }),
    ).toEqual([]);
  });
});

describe("plannedNotices", () => {
  it("schedules every future reminder within the horizon", () => {
    const planned = plannedNotices(
      [lesson(60), deadline(30 * 60), deadline(30, { id: "cls-8" })],
      now,
      prefs,
    );
    // The class at 45 min out, the deadline at 6 h and 29 h out; the
    // 30-minute deadline's reminders are already due, not planned.
    expect(planned.map((item) => (item.fireAt - now) / minute)).toEqual([
      45,
      6 * 60,
      29 * 60,
    ]);
    expect(planned[1].title).toBe("Assignment due in 1 day");
    expect(planned[2].title).toBe("Assignment due in 1 h");
  });

  it("stops at the horizon and respects preferences", () => {
    expect(plannedNotices([lesson(8 * 24 * 60)], now, prefs)).toEqual([]);
    expect(
      plannedNotices([lesson(60)], now, { classes: false, deadlines: true }),
    ).toEqual([]);
    expect(
      plannedNotices([deadline(120, { submission: "submitted" })], now, prefs),
    ).toEqual([]);
  });
});

describe("noticeId", () => {
  it("is a stable positive 31-bit integer", () => {
    const key = noticeKey(lesson(10), classLead);
    expect(noticeId(key)).toBe(noticeId(key));
    expect(noticeId(key)).toBeGreaterThan(0);
    expect(noticeId(key)).toBeLessThan(2 ** 31);
    expect(noticeId(key)).not.toBe(noticeId(`${key}x`));
  });
});
