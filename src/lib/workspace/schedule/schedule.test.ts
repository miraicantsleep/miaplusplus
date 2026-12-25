import { describe, expect, it } from "vitest";
import type { AgendaEvent } from "../data";
import type { ExamItem } from "./exams";
import {
  blockName,
  byTime,
  examTopic,
  hoursIn,
  placeFlags,
  visibleDays,
} from "./schedule";

const due = (id: string, time: string) =>
  ({ id, time, kind: "deadline", title: id }) as AgendaEvent;

describe("byTime", () => {
  it("groups deadlines that share a due time, in order", () => {
    expect(
      byTime([due("a", "10:00"), due("b", "23:59"), due("c", "23:59")]).map(
        (group) => [group.time, group.events.map((event) => event.id)],
      ),
    ).toEqual([
      ["10:00", ["a"]],
      ["23:59", ["b", "c"]],
    ]);
  });
});

describe("blockName", () => {
  const name = (title: string, classLetter?: string) =>
    blockName({ title, classLetter } as AgendaEvent);

  it("leaves out the letter of the class", () => {
    expect(name("Jaringan Komputer (A)", "A")).toBe("Jaringan Komputer");
    expect(name("Bahasa Inggris (12)", " 12 ")).toBe("Bahasa Inggris");
  });

  it("keeps every other word of the name", () => {
    expect(name("Kalkulus (Praktikum) (B)", "B")).toBe("Kalkulus (Praktikum)");
    expect(name("Kalkulus (Praktikum)", "B")).toBe("Kalkulus (Praktikum)");
    expect(name("Digital Forensic (T)")).toBe("Digital Forensic (T)");
  });
});

describe("visibleDays", () => {
  it("shows a week from its Monday", () => {
    const days = visibleDays("week", "2026-12-27");
    expect(days).toHaveLength(7);
    expect([days[0], days[6]]).toEqual(["2026-12-21", "2026-12-27"]);
  });

  it("shows a month in whole weeks, and no more than it needs", () => {
    const ends = (date: string) => {
      const days = visibleDays("month", date);
      return [days.length, days[0], days[days.length - 1]];
    };
    expect(ends("2026-12-25")).toEqual([35, "2026-11-30", "2027-01-03"]);
    expect(ends("2027-02-10")).toEqual([28, "2027-02-01", "2027-02-28"]);
    expect(ends("2027-05-31")).toEqual([42, "2027-04-26", "2027-06-06"]);
  });
});

describe("hoursIn", () => {
  it("counts both ends of the range", () => {
    expect(hoursIn({ start: 7 * 60, end: 10 * 60 })).toEqual([7, 8, 9, 10]);
  });
});

describe("placeFlags", () => {
  const range = { start: 7 * 60, end: 24 * 60 };
  const place = (...deadlines: AgendaEvent[]) =>
    placeFlags(deadlines, range, 20, () => 160).map(
      ({ time, line, before }) => [time, line, before],
    );

  it("puts the label before a flag at the end of the day", () => {
    expect(place(due("a", "10:00"), due("b", "23:59"))).toEqual([
      ["10:00", 0, false],
      ["23:59", 0, true],
    ]);
  });

  it("moves a label that would run into another to the next line", () => {
    expect(place(due("a", "10:00"), due("b", "12:00"))).toEqual([
      ["10:00", 0, false],
      ["12:00", 1, false],
    ]);
    expect(place(due("a", "22:00"), due("b", "23:59"))).toEqual([
      ["22:00", 0, true],
      ["23:59", 1, true],
    ]);
  });

  it("keeps what is due after the last hour past the end of the scale", () => {
    const flags = placeFlags(
      [due("a", "17:30"), due("b", "21:00"), due("c", "23:59")],
      { start: 7 * 60, end: 18 * 60 },
      20,
      () => 0,
      30,
    );
    expect(flags.map(({ from, to, line }) => [from, to, line])).toEqual([
      [1030, 1070, 0],
      [1090, 1130, 0],
      [1090, 1130, 1],
    ]);
  });

  it("gives deadlines at the same time one flag", () => {
    expect(place(due("a", "23:59"), due("b", "23:59"))).toHaveLength(1);
  });
});

describe("examTopic", () => {
  const topic = (kind: ExamItem["kind"], title: string) =>
    examTopic({
      kind,
      title,
      course: "Cloud Computing (T)",
      courseIdentity: "Komputasi Awan",
    } as ExamItem);

  it("drops a title that only repeats the kind and the course", () => {
    expect(topic("UAS", "EAS — Evaluasi Akhir Semester")).toBe("");
    expect(topic("UTS", "UTS Komputasi Awan")).toBe("");
    expect(topic("Special", "Cloud Computing (T)")).toBe("");
  });

  it("keeps a title that says anything more", () => {
    for (const [kind, title] of [
      ["UAS", "UAS open book"],
      ["UAS", "Final Exam — Cloud Architecture"],
      ["Exam", "Ujian 2"],
      // What a special session is for is never said by its kind.
      ["Special", "Evaluasi"],
    ] as const)
      expect(topic(kind, title)).toBe(title);
  });
});
