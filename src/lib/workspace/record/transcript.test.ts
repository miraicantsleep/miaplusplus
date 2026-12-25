import { describe, expect, it } from "vitest";
import type { Transcript, TranscriptCourse } from "../data";
import {
  average,
  bySemester,
  distribution,
  gradedCourses,
  totalSks,
  transcriptSource,
} from "./transcript";

const row = (
  code: string,
  sks: number,
  letter: string,
  points: number | null,
  smt: string,
): TranscriptCourse => ({
  kode_mk: `${code}  `,
  nama: code,
  nama_en: null,
  sks,
  nilai_huruf: letter,
  nilai_angka: points,
  semester: `Sem ${smt}`,
  id_smt: smt,
  id_tahap_kuliah: 2,
});

const courses = gradedCourses([
  row("A1", 4, "A", 4, "20231"),
  row("B1", 2, "C", 2, "20231"),
  row("C1", 3, "AB", null, "20232"),
  row("Z0", 0, "A", 4, "20232"),
  row("X9", 3, "", null, "20232"),
  row("X8", 3, " ", 0, "20241"),
]);

describe("transcript", () => {
  it("keeps courses with SKS and a known grade", () => {
    expect(courses.map((c) => c.code)).toEqual(["A1", "B1", "C1"]);
    // A missing nilai_angka falls back to the letter.
    expect(courses[2].points).toBe(3.5);
  });

  it("weights averages by SKS", () => {
    // (16 + 4 + 10.5) / 9 = 3.39
    expect(average(courses)).toBe(3.39);
    expect(average([])).toBeNull();
  });

  it("groups semesters with their IPS, newest first", () => {
    const groups = bySemester(courses);
    expect(groups.map((g) => [g.id, g.sks, g.ips])).toEqual([
      ["20232", 3, 3.5],
      ["20231", 6, 3.33],
    ]);
  });

  it("adds up the SKS that count", () => {
    expect(totalSks(courses)).toBe(9);
  });

  it("counts letters, best first", () => {
    expect(distribution(courses)).toEqual([
      { letter: "A", count: 1 },
      { letter: "AB", count: 1 },
      { letter: "C", count: 1 },
    ]);
  });
});

describe("transcriptSource", () => {
  const ws = {
    demo: false,
    transcript: null,
    transcriptError: "",
    miaState: "connected",
  };
  const transcript = { transkrip: [] } as unknown as Transcript;

  it("is on its way until MIA answers or fails", () => {
    expect(transcriptSource(ws)).toEqual({ data: null, loading: true });
    expect(transcriptSource({ ...ws, miaState: undefined }).loading).toBe(true);
    expect(transcriptSource({ ...ws, transcriptError: "No." }).loading).toBe(
      false,
    );
    expect(transcriptSource({ ...ws, miaState: "failed" }).loading).toBe(false);
  });

  it("keeps showing what it has", () => {
    expect(
      transcriptSource({ ...ws, transcript, transcriptError: "No." }),
    ).toEqual({ data: transcript, loading: false });
  });

  it("has sample courses without an account", () => {
    const { data, loading } = transcriptSource({ ...ws, demo: true });
    expect(data?.transkrip.length).toBeGreaterThan(0);
    expect(loading).toBe(false);
  });
});
