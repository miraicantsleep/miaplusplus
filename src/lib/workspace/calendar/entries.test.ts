import { describe, expect, it } from "vitest";
import type { AgendaEvent, MiaCourse } from "../data";
import type { ExamItem } from "../schedule/exams";
import {
  classEntries,
  deadlineEntries,
  savedCalendarPrefs,
  timetableSlots,
} from "./entries";

const at = (time: string) => Date.parse(`${time}:00+07:00`);
const from = at("2026-12-02T00:00");

const lesson = (overrides: Partial<AgendaEvent> = {}): AgendaEvent => ({
  id: "mia-IF1-A-recurring-0-w1",
  kind: "class",
  title: "Basis Data (A)",
  course: "IF1",
  courseCode: "IF1",
  classLetter: "A",
  date: "2026-12-07",
  time: "07:00",
  endTime: "09:30",
  location: "IF-101",
  ...overrides,
});

const exam = (overrides: Partial<ExamItem> = {}): ExamItem => ({
  id: "presensi-exam-42-2026-12-07-07:00",
  kind: "UAS",
  title: "Evaluasi akhir semester",
  course: "Basis Data (A)",
  date: "2026-12-07",
  time: "07:00",
  endTime: "09:00",
  source: "presensi",
  ...overrides,
});

describe("classes for the phone's calendar", () => {
  it("are one event for each start, from today on", () => {
    const entries = classEntries(
      [
        lesson(),
        lesson({ id: "mia-IF1-A-recurring-0-w2", date: "2026-12-14" }),
        // The same start again, in a second room.
        lesson({ id: "mia-IF1-A-dated-1", location: "IF-102" }),
        lesson({ date: "2026-12-01" }),
      ],
      [],
      from,
    );
    expect(entries).toEqual([
      {
        key: "class|IF1|A|2026-12-07|07:00",
        kind: "class",
        slot: "w|IF1|A|0|07:00",
        title: "Basis Data (A)",
        start: at("2026-12-07T07:00"),
        end: at("2026-12-07T09:30"),
        location: "IF-101",
        note: "IF1",
      },
      expect.objectContaining({ key: "class|IF1|A|2026-12-14|07:00" }),
    ]);
  });

  it("last an hour when MIA gives no end that can be right", () => {
    for (const endTime of [undefined, "06:00"])
      expect(classEntries([lesson({ endTime })], [], from)[0].end).toBe(
        at("2026-12-07T08:00"),
      );
  });

  it("are named after the exam that takes their place", () => {
    const entries = classEntries([lesson()], [exam()], from);
    expect(entries).toHaveLength(1);
    expect(entries[0]).toMatchObject({
      key: "class|IF1|A|2026-12-07|07:00",
      kind: "exam",
      title: "UAS: Basis Data (A)",
      location: "IF-101",
    });
  });

  it("have an exam at its own time beside them", () => {
    const entries = classEntries(
      [lesson()],
      [
        exam({ date: "2026-12-09", time: "13:00", endTime: "15:00" }),
        exam({ id: "past", date: "2026-12-01" }),
        exam({ id: "work", source: "classroom", date: "2026-12-10" }),
        exam({ id: "session", kind: "Special", date: "2026-12-11" }),
      ],
      from,
    );
    expect(entries.map((entry) => [entry.kind, entry.title])).toEqual([
      ["class", "Basis Data (A)"],
      ["exam", "UAS: Basis Data (A)"],
    ]);
  });
});

describe("deadlines for the phone's calendar", () => {
  const work = (overrides: Partial<AgendaEvent> = {}): AgendaEvent => ({
    id: "classroom-7",
    kind: "deadline",
    title: "Tugas 1",
    course: "Basis Data (A)",
    date: "2026-12-04",
    time: "00:00",
    timestamp: at("2026-12-04T00:00"),
    url: "https://classroom.its.ac.id/mod/assign/view.php?id=7",
    ...overrides,
  });

  it("end when the work is due, on the evening before for midnight", () => {
    expect(deadlineEntries([work()], from, "id")).toEqual([
      {
        key: "classroom-7",
        kind: "deadline",
        title: "Deadline: Tugas 1",
        start: at("2026-12-03T23:30"),
        end: at("2026-12-04T00:00"),
        note: "Basis Data (A)\nhttps://classroom.its.ac.id/mod/assign/view.php?id=7",
      },
    ]);
  });

  it("are only those with a date and something still to do", () => {
    const rest = [
      work({ submission: "submitted" }),
      work({ submission: "nothing_to_submit" }),
      work({ settled: true }),
      work({ undated: true }),
      work({ dateless: true }),
      work({ timestamp: at("2026-12-01T23:59") }),
      lesson(),
    ];
    expect(deadlineEntries(rest, from, "en")).toEqual([]);
  });
});

describe("the timetable's slots", () => {
  it("name weekly ones by weekday and dated ones by date", () => {
    const slot = (tanggal: string | null, jam_mulai: string | null) => ({
      nama_hari_en: null,
      nama_hari: "Rabu",
      tanggal,
      jam_mulai,
      jam_selesai: null,
      kode_ruang: null,
    });
    const course: MiaCourse = {
      nama_mk: "Basis Data",
      kode_mk: "IF1",
      kelas: "A",
      jadwal_berulang: [slot(null, "07.00"), slot(null, null)],
      jadwal_khusus: [slot("2026-12-09", "13:00")],
    };
    expect(timetableSlots([course, course])).toEqual([
      "d|IF1|A|2026-12-09|13:00",
      "w|IF1|A|2|07:00",
    ]);
  });
});

describe("the saved choice", () => {
  it("is off at first and when damaged", () => {
    for (const saved of [null, {}, { calendar: 3 }, { calendar: { id: 1 } }])
      expect(savedCalendarPrefs(saved)).toEqual({
        calendar: null,
        deadlines: true,
        alerts: true,
      });
    expect(
      savedCalendarPrefs({
        calendar: { id: "4", name: "Kuliah" },
        deadlines: false,
        alerts: false,
      }),
    ).toEqual({
      calendar: { id: "4", name: "Kuliah" },
      deadlines: false,
      alerts: false,
    });
  });
});
