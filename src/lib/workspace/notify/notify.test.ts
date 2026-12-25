import { describe, expect, it } from "vitest";
import { classEvents, type AgendaEvent, type MiaCourse } from "../data";
import type { ClassroomMaterials } from "../materials/materials";
import {
  checkInNotices,
  classLead,
  dueNotices,
  materialIds,
  materialPollInterval,
  newMaterialNotices,
  noticeId,
  noticeKey,
  notificationText,
  plannedNotices,
  remindersToArm,
  savedMaterialIds,
  savedPrefs,
  savedSent,
} from "./notify";

const minute = 60_000;
const now = Date.parse("2026-12-02T08:00:00+07:00");
const prefs = { classes: true, deadlines: true, materials: true };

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

  it("does not repeat a class reminder planned the week before", () => {
    const course: MiaCourse = {
      nama_mk: "Kalkulus",
      kode_mk: "SM1",
      kelas: "A",
      jadwal_berulang: [
        {
          nama_hari_en: "Monday",
          nama_hari: "Senin",
          tanggal: null,
          jam_mulai: "07:00",
          jam_selesai: "09:30",
          kode_ruang: "IF-1",
        },
      ],
      jadwal_khusus: [],
    };
    // Sunday evening: Android is handed Monday's class, still next week's.
    const planned = plannedNotices(
      classEvents([course], "2026-10-11", 2),
      Date.parse("2026-10-11T20:00:00+07:00"),
      prefs,
    );
    expect(planned.map((item) => item.key)).toEqual([
      "mia-SM1-A-recurring-0-1@1791763200000#1800000",
    ]);
    const sent = new Set(planned.map((item) => item.key));
    const dueOn = (day: string, sent: ReadonlySet<string>) =>
      dueNotices(
        classEvents([course], day),
        Date.parse(`${day}T06:45:00+07:00`),
        sent,
        prefs,
      );
    expect(dueOn("2026-10-12", new Set())).toHaveLength(1);
    expect(dueOn("2026-10-12", sent)).toEqual([]);
    // A week later it is another class, with a reminder of its own.
    expect(dueOn("2026-10-19", sent)).toHaveLength(1);
  });

  it("keys each week of a recurring class separately", () => {
    expect(noticeKey(lesson(10), classLead)).not.toBe(
      noticeKey(lesson(10 + 7 * 24 * 60), classLead),
    );
  });

  it("respects the per-kind preferences", () => {
    const events = [lesson(10), deadline(30)];
    expect(
      dueNotices(events, now, new Set(), {
        classes: false,
        deadlines: true,
        materials: true,
      }),
    ).toHaveLength(1);
    expect(
      dueNotices(events, now, new Set(), {
        classes: false,
        deadlines: false,
        materials: true,
      }),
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
    expect(notice.title).toBe("Check in to Computer Networks (A)");
    expect(
      checkInNotices(live, ends(90), now, new Set(["checkin-9123"]), prefs),
    ).toEqual([]);
  });

  it("gives a last call with 30 minutes left, once", () => {
    const sent = new Set(["checkin-9123"]);
    expect(checkInNotices(live, ends(31), now, sent, prefs)).toEqual([]);
    const [notice] = checkInNotices(live, ends(29), now, sent, prefs);
    expect(notice.key).toBe("checkin-last-9123");
    expect(notice.title).toBe("Presensi still waiting: Computer Networks (A)");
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
        materials: true,
      }),
    ).toEqual([]);
  });

  it("without an end time, only the first prompt", () => {
    expect(
      keys(checkInNotices(live, undefined, now, new Set(), prefs)),
    ).toEqual(["checkin-9123"]);
  });

  it("does not open again after the last call", () => {
    // Once the class is over its end time is no longer passed in, while MIA
    // can report the meeting as running for a few minutes more.
    const sent = new Set(["checkin-last-9123"]);
    expect(checkInNotices(live, undefined, now, sent, prefs)).toEqual([]);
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

describe("notificationText", () => {
  it("gives Android the whole text to expand to", () => {
    const [notice] = dueNotices([deadline(30)], now, new Set(), prefs);
    expect(notificationText(notice)).toEqual({
      title: "Assignment due in 30 min",
      body: "Report, IF2. Due at 08:30 WIB.",
      largeBody: "Report, IF2. Due at 08:30 WIB.",
    });
  });
});

describe("newMaterialNotices", () => {
  const sample: ClassroomMaterials = {
    complete: true,
    courses: [
      {
        id: 101,
        name: "Forensik Digital (T)",
        url: "https://classroom.its.ac.id/course/view.php?id=101",
        dated: true,
        sections: [
          {
            title: "Week 10",
            url: null,
            materials: [
              {
                id: 501,
                name: "Memory Forensics Slides",
                kind: "file",
                url: "https://classroom.its.ac.id/mod/resource/view.php?id=501",
                fileType: "pdf",
                updatedAt: 1_764_637_200,
              },
              {
                id: 502,
                name: "Lab 5 Worksheet",
                kind: "file",
                url: "https://classroom.its.ac.id/mod/resource/view.php?id=502",
                fileType: "document",
                updatedAt: 1_764_637_260,
              },
              {
                id: 503,
                name: "Sample Disk Image",
                kind: "link",
                url: "https://classroom.its.ac.id/mod/url/view.php?id=503",
                fileType: null,
                updatedAt: 1_764_637_320,
              },
            ],
          },
        ],
      },
      {
        id: 202,
        name: "Komputasi Awan (T)",
        url: "https://classroom.its.ac.id/course/view.php?id=202",
        dated: true,
        sections: [
          {
            title: "Week 10",
            url: null,
            materials: [
              {
                id: 601,
                name: "Kubernetes Architecture",
                kind: "file",
                url: "https://classroom.its.ac.id/mod/resource/view.php?id=601",
                fileType: "powerpoint",
                updatedAt: 1_764_637_400,
              },
            ],
          },
        ],
      },
    ],
  };

  it("uses a 30-minute background polling interval", () => {
    expect(materialPollInterval).toBe(30 * minute);
  });

  it("collects every unique material id across courses", () => {
    expect(materialIds(sample)).toEqual([501, 502, 503, 601]);
    expect(materialIds(null)).toEqual([]);
  });

  it("notifies for a single new material with the course and item title", () => {
    const seen = new Set([501, 502, 503]);
    const notices = newMaterialNotices(sample, seen, now, new Set(), prefs, {
      courseName: () => "Cloud Computing (T)",
    });
    expect(notices).toEqual([
      {
        key: "material-202-601",
        at: now,
        title: "New material in Cloud Computing (T)",
        body: "Kubernetes Architecture",
      },
    ]);
  });

  it("groups two new materials in one course into one notice", () => {
    const seen = new Set([501, 601]);
    const [notice] = newMaterialNotices(sample, seen, now, new Set(), prefs);
    expect(notice.key).toBe("material-101-502,503");
    expect(notice.title).toBe("2 new materials in Forensik Digital (T)");
    expect(notice.body).toBe("Lab 5 Worksheet and Sample Disk Image");
  });

  it("summarizes three or more new materials in one course cleanly", () => {
    const seen = new Set([601]);
    const [notice] = newMaterialNotices(sample, seen, now, new Set(), prefs);
    expect(notice.key).toBe("material-101-501,502,503");
    expect(notice.title).toBe("3 new materials in Forensik Digital (T)");
    expect(notice.body).toBe("Memory Forensics Slides and 2 more");
  });

  it("formats Indonesian notices naturally", () => {
    const seen = new Set([501]);
    const notices = newMaterialNotices(sample, seen, now, new Set(), prefs, {
      language: "id",
    });
    expect(notices).toHaveLength(2);
    expect(notices[0].title).toBe("2 materi baru di Forensik Digital (T)");
    expect(notices[0].body).toBe("Lab 5 Worksheet dan Sample Disk Image");
    expect(notices[1].title).toBe("Materi baru di Komputasi Awan (T)");
    expect(notices[1].body).toBe("Kubernetes Architecture");
  });

  it("stays quiet when everything was seen, already sent, or disabled", () => {
    const allSeen = new Set(materialIds(sample));
    expect(newMaterialNotices(sample, allSeen, now, new Set(), prefs)).toEqual(
      [],
    );
    expect(
      newMaterialNotices(
        sample,
        new Set([501, 502, 503]),
        now,
        new Set(["material-202-601"]),
        prefs,
      ),
    ).toEqual([]);
    expect(
      newMaterialNotices(sample, new Set(), now, new Set(), {
        ...prefs,
        materials: false,
      }),
    ).toEqual([]);
    expect(newMaterialNotices(null, new Set(), now, new Set(), prefs)).toEqual(
      [],
    );
  });
});

describe("remindersToArm", () => {
  const plan = [1, 2, 3].map((id) => ({
    id,
    key: `k${id}`,
    at: now,
    fireAt: now,
    title: "",
    body: "",
  }));

  it("arms every reminder on a session's first plan, even ones listed as held", () => {
    // After a force stop the plugin still lists 1 and 2, but holds no alarm.
    expect(remindersToArm(plan, [1, 2], false).map((item) => item.id)).toEqual([
      1, 2, 3,
    ]);
  });

  it("then arms only the reminders Android does not hold yet", () => {
    expect(remindersToArm(plan, [1, 2], true).map((item) => item.id)).toEqual([
      3,
    ]);
  });

  it("from outdated data, brings back none that a background check dropped", () => {
    // Android holds 1, held 2 until a check dropped it, and never had 3.
    const sent = new Set(["k1", "k2"]);
    const armed = (before: boolean) =>
      remindersToArm(plan, [1], before, sent).map((item) => item.id);
    expect(armed(false)).toEqual([1, 3]);
    expect(armed(true)).toEqual([3]);
  });

  it("from outdated data, leaves a class with the reminder armed last week", () => {
    const key = "mia-SM1-A-recurring-0@1791763200000#1800000";
    const sent = new Set([key.replace("@", "-1@")]);
    expect(remindersToArm([{ ...plan[0], key }], [9], false, sent)).toEqual([]);
  });
});

describe("saved reminder data", () => {
  const nothing = [null, undefined, 7, "text", ["x"], {}];

  it("starts with every switch on and keeps each saved choice", () => {
    const on = {
      enabled: true,
      classes: true,
      deadlines: true,
      materials: true,
      background: true,
    };
    for (const saved of nothing) expect(savedPrefs(saved)).toEqual(on);
    expect(
      savedPrefs({
        classes: false,
        deadlines: "no",
        background: false,
        other: false,
      }),
    ).toEqual({ ...on, classes: false, background: false });
  });

  it("forgets a sent reminder two days after its event", () => {
    const twoDays = 2 * 24 * 60 * minute;
    const saved = {
      old: now - twoDays,
      recent: now - twoDays + 1,
      later: now + minute,
      damaged: "soon",
    };
    expect([...savedSent(saved, now).keys()]).toEqual(["recent", "later"]);
    expect(savedSent(saved, now).get("later")).toBe(now + minute);
    for (const saved of nothing) expect(savedSent(saved, now).size).toBe(0);
  });

  it("reads the seen materials of each account, even when it has none", () => {
    const seen = savedMaterialIds({
      student: [3, 1, 3, "2", null],
      fresh: [],
      damaged: "x",
    });
    expect([...seen.keys()]).toEqual(["student", "fresh"]);
    expect([...seen.get("student")!]).toEqual([3, 1]);
    expect(seen.get("fresh")!.size).toBe(0);
    for (const saved of nothing) expect(savedMaterialIds(saved).size).toBe(0);
  });
});
