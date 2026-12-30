import { describe, expect, it } from "vitest";
import { addDays, classEvents, type Meeting, type MiaCourse } from "../data";
import {
  matchCourse,
  matchPresensi,
  semesterClasses,
  type CoursePresensi,
} from "./semester";

// Wednesday; the week runs 30 Nov to 6 Dec.
const today = "2026-12-02";

const weekly = (day: string) => ({
  nama_hari_en: day,
  nama_hari: null,
  tanggal: null,
  jam_mulai: "07:00",
  jam_selesai: "09:30",
  kode_ruang: "IF-101",
});

const course = (overrides: Partial<MiaCourse> = {}): MiaCourse => ({
  nama_mk: "Software Engineering",
  kode_mk: "IF1",
  kelas: "A",
  jadwal_berulang: [weekly("Monday")],
  jadwal_khusus: [],
  ...overrides,
});

const meeting = (
  number: number,
  tanggal: string | null,
  overrides: Partial<Meeting> = {},
): Meeting => ({
  pertemuan_ke: number,
  tanggal,
  jam_mulai: "07:00",
  jam_selesai: "09:30",
  jenis_hadir: "H",
  topik_kuliah: null,
  topik_kuliah_en: null,
  ruangan: "IF-101",
  dosen: null,
  ...overrides,
});

const presensiFor = (
  meetings: Meeting[] | null,
  planned?: number,
): CoursePresensi => ({
  course: {
    id_kelas: "42",
    nama_mk: "Software Engineering",
    nama_kelas: "A",
    is_wajib_presensi: true,
  },
  meetings,
  planned,
});

function build(
  courses: MiaCourse[],
  presensi: CoursePresensi[] | null,
  teachingWeek: number | null = 3,
  on = today,
) {
  return semesterClasses({
    courses,
    current: classEvents(courses, on),
    presensi,
    today: on,
    teachingWeek,
  });
}

describe("semesterClasses", () => {
  it("takes earlier weeks from Presensi as they happened", () => {
    const events = build(
      [course()],
      [
        presensiFor(
          [
            meeting(1, "2026-11-16", { jenis_hadir: "A" }),
            // Moved to Tuesday afternoon that week.
            meeting(2, "2026-11-24", {
              jam_mulai: "13:00",
              jam_selesai: "15:30",
            }),
            meeting(3, "2026-11-30", { jenis_hadir: null }),
          ],
          4,
        ),
      ],
    );
    const past = events.filter((event) => event.date < "2026-11-30");
    expect(past.map((event) => [event.date, event.time])).toEqual([
      ["2026-11-16", "07:00"],
      ["2026-11-24", "13:00"],
    ]);
    expect(past[0].description).toBe("Meeting 1: Absent.");
    expect(past[0].url).toContain("id_kelas=42");
  });

  it("repeats the timetable only for the meetings still planned", () => {
    const events = build(
      [course()],
      [presensiFor([meeting(1, "2026-11-23"), meeting(2, "2026-11-30")], 4)],
    );
    const later = events
      .filter((event) => event.date > "2026-12-06")
      .map((event) => event.date);
    expect(later).toEqual(["2026-12-07", "2026-12-14"]);
  });

  it("keeps a dated change over the regular class it replaces", () => {
    const events = build(
      [
        course({
          jadwal_khusus: [
            {
              nama_hari_en: null,
              nama_hari: null,
              tanggal: "2026-12-07",
              jam_mulai: "07:00",
              jam_selesai: "09:30",
              kode_ruang: "IF-205",
            },
          ],
        }),
      ],
      [presensiFor([meeting(1, "2026-11-30")], 3)],
    );
    const onDay = events.filter((event) => event.date === "2026-12-07");
    expect(onDay).toHaveLength(1);
    expect(onDay[0].location).toBe("IF-205");
  });

  it("keeps the other weeks when a room changes this week", () => {
    const moved = course({
      jadwal_khusus: [
        { ...weekly("Monday"), tanggal: "2026-11-30", kode_ruang: "ONLINE" },
      ],
    });
    const rooms = (presensi: CoursePresensi[], teachingWeek: number) =>
      build([moved], presensi, teachingWeek).map((event) => [
        event.date,
        event.location,
      ]);
    expect(rooms([presensiFor([meeting(1, "2026-11-23")], 16)], 12)).toEqual([
      ["2026-11-23", "IF-101"],
      ["2026-11-30", "ONLINE"],
      ["2026-12-07", "IF-101"],
      ["2026-12-14", "IF-101"],
      ["2026-12-21", "IF-101"],
      ["2026-12-28", "IF-101"],
    ]);
    // The same when Presensi does not know the class.
    expect(rooms([], 15)).toContainEqual(["2026-11-23", "IF-101"]);
    expect(rooms([], 15)).toContainEqual(["2026-12-07", "IF-101"]);
  });

  it("leaves earlier weeks empty while Presensi loads", () => {
    const events = build([course()], null);
    expect(events.some((event) => event.date < "2026-11-30")).toBe(false);
  });

  it("repeats over the semester when Presensi has no such class", () => {
    const events = build(
      [course({ nama_mk: "Networks" })],
      [presensiFor([])],
      3,
    );
    const dates = events.map((event) => event.date);
    expect(dates[0]).toBe("2026-11-16");
    expect(dates).toContain("2026-12-07");
    // Week 3 of 16 leaves 13 weeks after this one.
    expect(dates.at(-1)).toBe(addWeeks("2026-11-30", 13));
  });
});

describe("semesterClasses and the lecturers' plan", () => {
  // The first of 16 lecture weeks; the last starts on 7 Dec.
  const start = "2026-08-24";
  /** Meetings on these weekdays (0 is Monday) in each of the first weeks. */
  const held = (weeks: number, ...days: number[]) =>
    Array.from({ length: weeks }, (_, week) =>
      days.map((day) => addDays(start, 7 * week + day)),
    )
      .flat()
      .map((date, index) => meeting(index + 1, date));
  const twiceWeekly = course({
    jadwal_berulang: [weekly("Monday"), weekly("Thursday")],
  });

  it("ends a twice-weekly class with the last lecture week", () => {
    const events = build(
      [twiceWeekly],
      [presensiFor(held(8, 0, 3), 32)],
      8,
      "2026-10-16",
    );
    expect(events).toHaveLength(32);
    expect(events.at(-1)?.date).toBe("2026-12-10");
  });

  it("adds no extra week for a class still to come this week", () => {
    const friday = course({ jadwal_berulang: [weekly("Friday")] });
    const presensi = [presensiFor(held(7, 4), 16)];
    const events = build([friday], presensi, 8, "2026-10-14");
    expect(events).toHaveLength(16);
    expect(events.at(-1)?.date).toBe("2026-12-11");
    // Until MIA says which week it is, only the plan is known.
    expect(build([friday], presensi, null, "2026-10-14").at(-1)?.date).toBe(
      "2026-12-18",
    );
  });

  it("adds no classes in the break for meetings never held", () => {
    const events = build(
      [course()],
      [presensiFor(held(14, 0), 16)],
      0,
      "2027-01-06",
    );
    // Not this week's either, though MIA still gives its timetable.
    expect(events.at(-1)?.date).toBe("2026-11-23");
  });

  it("goes on to the last lecture week when the plan did not load", () => {
    const held = [
      meeting(1, "2026-11-16"),
      meeting(2, "2026-11-23"),
      meeting(3, "2026-11-30"),
    ];
    const later = (teachingWeek: number | null) =>
      build([course()], [presensiFor(held)], teachingWeek).filter(
        (event) => event.date > "2026-12-06",
      ).length;
    expect(later(3)).toBe(13);
    expect(later(16)).toBe(0);
    expect(later(0)).toBe(0);
    expect(later(null)).toBe(1);
  });

  it("reads a plan of 16 for a twice-weekly class as weeks", () => {
    for (const [week, day] of [
      [8, "2026-10-16"],
      // More meetings have been held than the plan's number by now.
      [10, "2026-10-30"],
    ] as const) {
      const events = build(
        [twiceWeekly],
        [presensiFor(held(week, 0, 3), 16)],
        week,
        day,
      );
      expect(events).toHaveLength(32);
      expect(events.at(-1)?.date).toBe("2026-12-10");
    }
  });
});

describe("semesterClasses at the week's edge", () => {
  it("looks one week ahead before the lecture week is known", () => {
    const events = build([course()], null, null);
    expect(events.map((event) => event.date)).toEqual([
      "2026-11-30",
      "2026-12-07",
    ]);
  });

  it("has no weekly classes outside the lecture weeks", () => {
    expect(build([course()], null, 16)).toHaveLength(1);
    for (const week of [0, 17, 20])
      expect(build([course()], null, week)).toEqual([]);
  });

  it("keeps a class that MIA dates outside the lecture weeks", () => {
    const moved = course({
      jadwal_khusus: [{ ...weekly("Thursday"), tanggal: "2026-12-03" }],
    });
    expect(build([moved], null, 17).map((event) => event.date)).toEqual([
      "2026-12-03",
    ]);
    const late = [presensiFor([meeting(16, "2026-11-30")], 16)];
    expect(build([course()], late, 17).map((event) => event.date)).toEqual([
      "2026-11-30",
    ]);
  });
});

describe("matchPresensi", () => {
  it("picks the class letter when two classes share a name", () => {
    const b = {
      ...presensiFor([]),
      course: { ...presensiFor([]).course, id_kelas: "43", nama_kelas: "B" },
    };
    expect(
      matchPresensi(course({ kelas: "B" }), [presensiFor([]), b])?.course
        .id_kelas,
    ).toBe("43");
  });
});

describe("matchCourse", () => {
  const presensi = (nama_kelas: string | null) => ({
    ...presensiFor([]).course,
    nama_kelas,
  });
  const a = course();
  const b = course({ kelas: "B" });

  it("pairs a Presensi class with its timetable course", () => {
    expect(matchCourse(presensi(" b"), [a, b])).toBe(b);
    // One class of that name is it, with or without a letter.
    expect(matchCourse(presensi(null), [a])).toBe(a);
    // Two and no letter to tell them apart: no guess.
    expect(matchCourse(presensi(null), [a, b])).toBeUndefined();
    expect(
      matchCourse({ ...presensi("A"), nama_mk: "Networks" }, [a, b]),
    ).toBeUndefined();
  });
});

function addWeeks(date: string, weeks: number) {
  const value = new Date(`${date}T12:00:00Z`);
  value.setUTCDate(value.getUTCDate() + weeks * 7);
  return value.toISOString().slice(0, 10);
}

describe("classEvents", () => {
  const friday = {
    nama_hari_en: "Friday",
    nama_hari: "Jumat",
    tanggal: "2026-12-04",
    jam_mulai: "10:00",
    jam_selesai: "12:00",
    kode_ruang: "IF-102",
  };

  it("gives this week's classes by default", () => {
    expect(classEvents([course()], today).map((event) => event.date)).toEqual([
      "2026-11-30",
    ]);
  });

  it("repeats weekly classes over the requested weeks, dated ones once", () => {
    const events = classEvents([course({ jadwal_khusus: [friday] })], today, 2);
    expect(events.map((event) => `${event.date} ${event.time}`)).toEqual([
      "2026-12-04 10:00",
      "2026-11-30 07:00",
      "2026-12-07 07:00",
    ]);
    expect(new Set(events.map((event) => event.id)).size).toBe(3);
  });

  it("lets a dated change replace only its own week's weekly class", () => {
    const moved = { ...friday, tanggal: "2026-12-07", jam_mulai: "07:00" };
    const events = classEvents([course({ jadwal_khusus: [moved] })], today, 2);
    expect(events.map((event) => `${event.date} ${event.time}`)).toEqual([
      "2026-12-07 07:00",
      "2026-11-30 07:00",
    ]);
  });
});
