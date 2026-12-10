import { describe, expect, it } from "vitest";
import { classEvents, type Meeting, type MiaCourse } from "../data";
import {
  matchPresensi,
  semesterClasses,
  type CoursePresensi,
} from "./semester";

// Wednesday; the week runs 30 Nov to 6 Dec.
const today = "2026-12-02";

const course = (overrides: Partial<MiaCourse> = {}): MiaCourse => ({
  nama_mk: "Software Engineering",
  kode_mk: "IF1",
  kelas: "A",
  jadwal_berulang: [
    {
      nama_hari_en: "Monday",
      nama_hari: "Senin",
      tanggal: null,
      jam_mulai: "07:00",
      jam_selesai: "09:30",
      kode_ruang: "IF-101",
    },
  ],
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
) {
  return semesterClasses({
    courses,
    current: classEvents(courses, today),
    presensi,
    today,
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

describe("semesterClasses at the week's edge", () => {
  it("looks one week ahead before the lecture week is known", () => {
    const events = build([course()], null, null);
    expect(events.map((event) => event.date)).toEqual([
      "2026-11-30",
      "2026-12-07",
    ]);
  });

  it("adds no later weeks outside the lecture period", () => {
    const events = build([course()], null, 0);
    expect(events.map((event) => event.date)).toEqual(["2026-11-30"]);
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
