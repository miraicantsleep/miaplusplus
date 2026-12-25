import { describe, expect, it } from "vitest";
import { daysBetween } from "./data";
import { dayLabel, readAt, relativeTime, timeAgo } from "./format";

const at = (moment: string) => Date.parse(`${moment}:00+07:00`);

describe("relativeTime", () => {
  it("counts days by the calendar, as the day beside it does", () => {
    const deadline = at("2026-12-08T23:59");
    // The same deadline is "Tomorrow, 23:59": 40 hours away, not two days.
    expect(dayLabel("2026-12-08", "2026-12-07")).toBe("Tomorrow");
    expect(relativeTime(deadline, at("2026-12-07T08:00"))).toBe("in 1 day");
    expect(relativeTime(deadline, at("2026-12-07T22:00"))).toBe("in 1 day");
    expect(relativeTime(deadline, at("2026-12-04T08:00"))).toBe("in 4 days");
    // 35 hours ahead, and past two midnights.
    expect(relativeTime(at("2026-12-09T08:00"), at("2026-12-07T21:00"))).toBe(
      "in 2 days",
    );
    expect(relativeTime(at("2026-12-07T08:00"), at("2026-12-08T21:00"))).toBe(
      "1 day ago",
    );
  });

  it("stays in hours and minutes under a day", () => {
    const now = at("2026-12-07T08:00");
    expect(relativeTime(at("2026-12-08T07:50"), now)).toBe("in 24 h");
    expect(relativeTime(at("2026-12-07T23:59"), now)).toBe("in 16 h");
    expect(relativeTime(at("2026-12-07T09:30"), now)).toBe("in 1 h 30 min");
    expect(relativeTime(at("2026-12-07T08:42"), now)).toBe("in 42 min");
    expect(relativeTime(now, now)).toBe("now");
  });

  it("never counts no days at all", () => {
    const night = Date.parse("2026-12-08T00:00:10+07:00");
    const end = Date.parse("2026-12-08T23:59:59+07:00");
    expect(relativeTime(end, night)).toBe("in 1 day");
  });

  it("words a reminder's lead time the same, whatever the hour", () => {
    expect(relativeTime(24 * 3_600_000, 0)).toBe("in 1 day");
    expect(relativeTime(3_600_000, 0)).toBe("in 1 h");
  });
});

describe("daysBetween", () => {
  it("goes over months and backwards", () => {
    expect(daysBetween("2026-12-12", "2026-12-15")).toBe(3);
    expect(daysBetween("2026-12-31", "2027-01-01")).toBe(1);
    expect(daysBetween("2026-12-15", "2026-12-12")).toBe(-3);
  });
});

describe("timeAgo", () => {
  const now = at("2026-12-08T12:00");

  it("never puts what just happened in the future", () => {
    // Read 45 seconds after the clock on screen last ticked.
    expect(timeAgo(now + 45_000, now)).toBe("just now");
    expect(timeAgo(now - 20_000, now, "id")).toBe("baru saja");
    expect(timeAgo(now - 45_000, now)).toBe("1 min ago");
    expect(timeAgo(at("2026-12-08T01:00"), now)).toBe("11 h ago");
  });
});

describe("readAt", () => {
  it("says the day when it was not today", () => {
    const read = at("2026-12-07T21:40");
    expect(readAt(read, "2026-12-07")).toBe("21:40");
    expect(readAt(read, "2026-12-08")).toBe("Mon 7 Dec, 21:40");
    expect(readAt(read, "2026-12-08", "id")).toBe("Sen, 7 Des, 21:40");
  });
});
