import { describe, expect, it } from "vitest";
import {
  awaitsLive,
  awaitsNewer,
  dueOnReturn,
  dueWhileIdle,
  type ReadTimes,
} from "./freshness";

const minute = 60_000;
/** Monday 7 December 2026, 09:00 in Jakarta. */
const now = Date.parse("2026-12-07T09:00:00+07:00");
const never: ReadTimes = { updatedAt: null, triedAt: null };
const read = (age: number, tried = age): ReadTimes => ({
  updatedAt: now - age,
  triedAt: now - tried,
});

/** Every source at the same age, except where the test says otherwise. */
function sources(source: ReadTimes, other: Record<string, ReadTimes> = {}) {
  return {
    classroom: source,
    timetable: source,
    materials: source,
    week: source,
    attendance: source,
    ...other,
  };
}

describe("dueOnReturn", () => {
  it("leaves everything read in the last half hour alone", () => {
    expect(Object.values(dueOnReturn(sources(read(30 * minute)), now))).toEqual(
      [false, false, false, false, false],
    );
  });

  it("reads all but attendance again after half an hour", () => {
    expect(dueOnReturn(sources(read(31 * minute)), now)).toEqual({
      classroom: true,
      timetable: true,
      materials: true,
      week: true,
      attendance: false,
    });
  });

  it("reads the week and attendance again once the day has changed", () => {
    // 00:05 on Monday, from an app last read at 23:50 on Sunday.
    const midnight = Date.parse("2026-12-07T00:05:00+07:00");
    const sunday = midnight - 15 * minute;
    const late = { updatedAt: sunday, triedAt: sunday };
    expect(dueOnReturn(sources(late), midnight)).toEqual({
      classroom: false,
      timetable: false,
      materials: false,
      week: true,
      attendance: true,
    });
  });

  it("counts days in Jakarta, not in UTC", () => {
    // 06:55 and 07:05 in Jakarta sit on two sides of midnight in UTC.
    const breakfast = Date.parse("2026-12-07T07:05:00+07:00");
    const at = breakfast - 10 * minute;
    const due = dueOnReturn(sources({ updatedAt: at, triedAt: at }), breakfast);
    expect(due.attendance).toBe(false);
  });

  it("does not ask for what nobody asked for yet", () => {
    expect(Object.values(dueOnReturn(sources(never), now))).toEqual([
      false,
      false,
      false,
      false,
      false,
    ]);
  });

  it("waits a minute after a try, so a failing service gets a break", () => {
    const failed = read(3 * 24 * 60 * minute, minute / 2);
    expect(Object.values(dueOnReturn(sources(failed), now))).toEqual([
      false,
      false,
      false,
      false,
      false,
    ]);
    const later = read(3 * 24 * 60 * minute, 2 * minute);
    expect(Object.values(dueOnReturn(sources(later), now))).toEqual([
      true,
      true,
      true,
      true,
      true,
    ]);
  });

  it("counts a source that never loaded from its last try", () => {
    const tried = (age: number) => ({ updatedAt: null, triedAt: now - age });
    expect(dueOnReturn(sources(tried(20 * minute)), now).classroom).toBe(false);
    expect(dueOnReturn(sources(tried(40 * minute)), now).classroom).toBe(true);
  });
});

describe("dueWhileIdle", () => {
  it("reads classes and deadlines again after an hour, each by its own age", () => {
    const due = dueWhileIdle(
      { classroom: read(61 * minute), timetable: read(59 * minute) },
      now,
    );
    expect(due).toEqual({ classroom: true, timetable: false });
  });

  it("waits for the first read", () => {
    expect(dueWhileIdle({ classroom: never, timetable: never }, now)).toEqual({
      classroom: false,
      timetable: false,
    });
  });
});

describe("awaitsLive", () => {
  it("holds only while a snapshot waits for its first live answer", () => {
    expect(awaitsLive({ cached: true, error: "" })).toBe(true);
    expect(awaitsLive({ cached: false, error: "" })).toBe(false);
    expect(awaitsLive({ cached: true, error: "Check your connection." })).toBe(
      false,
    );
  });
});

describe("awaitsNewer", () => {
  const source = { loading: false, cached: false, error: "" };

  it("holds while a service connects or a read is under way", () => {
    expect(awaitsNewer("checking", source)).toBe(true);
    expect(awaitsNewer("connected", { ...source, loading: true })).toBe(true);
    // Connected a moment ago, so its first read is about to start.
    expect(awaitsNewer("connected", { ...source, cached: true })).toBe(true);
    expect(awaitsNewer("connected", source)).toBe(false);
  });

  it("expects nothing after a failure", () => {
    const snapshot = { ...source, cached: true };
    expect(awaitsNewer("failed", snapshot)).toBe(false);
    expect(
      awaitsNewer("connected", {
        ...snapshot,
        error: "Check your connection.",
      }),
    ).toBe(false);
  });
});
