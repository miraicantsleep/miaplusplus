import {
  sampleTranscript,
  type Transcript,
  type TranscriptCourse,
} from "../data";
import { localizedName } from "../classroom/course-names";
import { translate, type Language } from "../../i18n/messages";
import { round2 } from "./record";

/** MIA's transcript, or the sample, and whether it is still on its way. */
export function transcriptSource(ws: {
  demo: boolean;
  transcript: Transcript | null;
  transcriptError: string;
  miaState?: string;
}) {
  const data = ws.demo ? sampleTranscript() : ws.transcript;
  return {
    data,
    loading: !data && !ws.transcriptError && ws.miaState !== "failed",
  };
}

/** ITS letter grades and their grade points. */
const gradePoints: Record<string, number> = {
  A: 4,
  AB: 3.5,
  B: 3,
  BC: 2.5,
  C: 2,
  D: 1,
  E: 0,
};
const gradeLetters = Object.keys(gradePoints);

export type GradedCourse = {
  code: string;
  name: string;
  sks: number;
  letter: string;
  points: number;
  semester: string;
  semesterId: string;
};

/** Courses with usable SKS and points, cleaned of MIA's padding. */
export function gradedCourses(
  rows: TranscriptCourse[],
  language?: Language,
): GradedCourse[] {
  const out: GradedCourse[] = [];
  for (const row of rows) {
    const letter = row.nilai_huruf?.trim().toUpperCase() ?? "";
    // No letter yet: the course is still running, whatever number it has.
    if (!letter || !row.sks || row.sks <= 0) continue;
    const points = row.nilai_angka ?? gradePoints[letter];
    if (points == null || points < 0 || points > 4) continue;
    out.push({
      code: row.kode_mk?.trim() ?? "",
      name: localizedName(
        language ?? "id",
        row.nama,
        row.nama_en,
        row.kode_mk?.trim() || translate(language ?? "en", "Course"),
      ),
      sks: row.sks,
      letter,
      points,
      semester: row.semester?.trim() || translate(language ?? "en", "Semester"),
      semesterId: String(row.id_smt ?? row.semester ?? ""),
    });
  }
  return out;
}

export const totalSks = (courses: GradedCourse[]) =>
  courses.reduce((sum, c) => sum + c.sks, 0);

/** SKS-weighted grade point average. */
export function average(courses: GradedCourse[]): number | null {
  const sks = totalSks(courses);
  if (!sks) return null;
  return round2(courses.reduce((sum, c) => sum + c.sks * c.points, 0) / sks);
}

export type SemesterGroup = {
  id: string;
  label: string;
  courses: GradedCourse[];
  sks: number;
  ips: number | null;
};

/** Courses grouped by the semester they were counted in, newest first. */
export function bySemester(courses: GradedCourse[]): SemesterGroup[] {
  const groups = new Map<string, SemesterGroup>();
  for (const course of courses) {
    const group = groups.get(course.semesterId) ?? {
      id: course.semesterId,
      label: course.semester,
      courses: [],
      sks: 0,
      ips: null,
    };
    group.courses.push(course);
    group.sks += course.sks;
    groups.set(course.semesterId, group);
  }
  return [...groups.values()]
    .map((group) => ({ ...group, ips: average(group.courses) }))
    .sort((a, b) => b.id.localeCompare(a.id));
}

/** How many courses got each letter grade, best first. */
export function distribution(courses: GradedCourse[]) {
  return gradeLetters
    .map((letter) => ({
      letter,
      count: courses.filter((c) => c.letter === letter).length,
    }))
    .filter((item) => item.count);
}
