import { describe, expect, it } from "vitest";
import type { AgendaEvent } from "../data";
import {
  checkInNotices,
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
  it("reminds about a class within 30 minutes of its start only", () => {
    const [notice] = dueNotices([lesson(29)], now, new Set(), prefs);
    expect(notice.title).toBe("Algorithms starts at 08:29");
    expect(notice.body).toBe("Room IF-101, IF1 class A.");
    expect(dueNotices([lesson(31)], now, new Set(), prefs)).toEqual([]);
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

describe("checkInNotices", () => {
  const live = {
    id_tm_kuliah: 9123,
    id_kelas: 77,
    nama_mk: "Jaringan Komputer",
    nama_mk_en: "Computer Networks",
    kelas: "A",
    kode_mk: "EF234302",
    jenis_tm: "L",
    status: "sedang_berlangsung",
    hadir_mhs: null,
    tm_mulai: "07:31",
  };
  /** The class ends this many minutes from now (08:00). */
  const ends = (minutes: number) => now + minutes * minute;
  const keys = (notices: { key: string }[]) => notices.map((n) => n.key);

  it("prompts once when check-in opens", () => {
    const [notice] = checkInNotices(live, ends(90), now, new Set(), prefs);
    expect(notice.key).toBe("checkin-9123");
    expect(notice.title).toBe("Check in to Jaringan Komputer");
    expect(
      checkInNotices(live, ends(90), now, new Set(["checkin-9123"]), prefs),
    ).toEqual([]);
  });

  it("gives a last call with 30 minutes left, once", () => {
    const sent = new Set(["checkin-9123"]);
    expect(checkInNotices(live, ends(31), now, sent, prefs)).toEqual([]);
    const [notice] = checkInNotices(live, ends(29), now, sent, prefs);
    expect(notice.key).toBe("checkin-last-9123");
    expect(notice.title).toBe("Presensi still waiting: Jaringan Komputer");
    expect(notice.body).toBe("You haven't checked in. Class ends at 08:29.");
    sent.add(notice.key);
    expect(checkInNotices(live, ends(10), now, sent, prefs)).toEqual([]);
  });

  it("sends only the last call when the app opens late", () => {
    expect(keys(checkInNotices(live, ends(20), now, new Set(), prefs))).toEqual(
      ["checkin-last-9123"],
    );
  });

  it("stays quiet after the class, after check-in, or with classes off", () => {
    expect(checkInNotices(live, ends(-1), now, new Set(), prefs)).toEqual([]);
    expect(
      checkInNotices(
        { ...live, hadir_mhs: "H" },
        ends(20),
        now,
        new Set(),
        prefs,
      ),
    ).toEqual([]);
    expect(
      checkInNotices(
        { ...live, status: "selesai" },
        ends(20),
        now,
        new Set(),
        prefs,
      ),
    ).toEqual([]);
    expect(checkInNotices(null, ends(20), now, new Set(), prefs)).toEqual([]);
    expect(
      checkInNotices(live, ends(20), now, new Set(), {
        classes: false,
        deadlines: true,
      }),
    ).toEqual([]);
  });

  it("without an end time, only the first prompt", () => {
    expect(
      keys(checkInNotices(live, undefined, now, new Set(), prefs)),
    ).toEqual(["checkin-9123"]);
  });
});

describe("plannedNotices", () => {
  it("schedules every future reminder within the horizon", () => {
    const planned = plannedNotices(
      [lesson(60), deadline(30 * 60), deadline(30, { id: "cls-8" })],
      now,
      prefs,
    );
    // The class at 30 min out, the deadline at 6 h and 29 h out; the
    // 30-minute deadline's reminders are already due, not planned.
    expect(planned.map((item) => (item.fireAt - now) / minute)).toEqual([
      30,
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
