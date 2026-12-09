import {
  addDays,
  miaDate,
  miaTime,
  type AgendaEvent,
  type Attendance,
  type MiaCourse,
} from "../data";
import { localizedName } from "../classroom/course-names";
import type { Language } from "../../i18n/messages";

export type ExamKind = "UTS" | "UAS" | "Exam" | "Special";

export type ExamItem = {
  id: string;
  kind: ExamKind;
  title: string;
  course: string;
  courseIdentity?: string;
  date: string;
  time: string;
  endTime?: string;
  location?: string;
  source: "mia" | "presensi" | "classroom";
  url?: string;
  event?: AgendaEvent;
};

const utsPattern =
  /\b(uts|ets|mid-?term)\b|evaluasi\s+tengah\s+semester|ujian\s+tengah/i;
const uasPattern =
  /\b(uas|eas|final\s+exam)\b|evaluasi\s+akhir\s+semester|ujian\s+akhir/i;
const genericExamPattern = /\b(ujian|exam)\b/i;

/** Recognizes ITS exam labels (UTS/ETS, UAS/EAS, Midterm, Final Exam) without guessing. */
export function detectExamTag(
  text: string | null | undefined,
): "UTS" | "UAS" | "Exam" | null {
  if (!text) return null;
  const clean = text.trim();
  if (!clean) return null;
  if (utsPattern.test(clean)) return "UTS";
  if (uasPattern.test(clean)) return "UAS";
  if (genericExamPattern.test(clean)) return "Exam";
  return null;
}

/**
 * Collects confirmed exams and special dated sessions from three proven sources:
 * 1) MIA `jadwal_khusus` special dated sessions
 * 2) Presensi meetings whose topic explicitly names UTS/ETS/UAS/EAS/Exam
 * 3) Classroom deadlines whose title explicitly names UTS/ETS/UAS/EAS/Exam
 */
export function collectExams(input: {
  courses: MiaCourse[];
  attendance: Attendance | null;
  deadlines: AgendaEvent[];
  language: Language;
}): ExamItem[] {
  const { courses, attendance, deadlines, language } = input;
  const out: ExamItem[] = [];
  const seen = new Set<string>();

  for (const course of courses) {
    const courseLabel = localizedName(
      language,
      course.nama_mk,
      course.nama_mk_en,
      course.nama_mk,
    );
    course.jadwal_khusus.forEach((slot, index) => {
      const date = miaDate(slot.tanggal);
      const time = miaTime(slot.jam_mulai);
      if (!date || !time) return;
      const meta = [slot.jenis, slot.keterangan, slot.topik]
        .filter(Boolean)
        .join(" ")
        .trim();
      const tag = detectExamTag(meta) ?? "Special";
      const key = `${course.kode_mk}|${date}|${time}`;
      if (!seen.add(key)) return;
      out.push({
        id: `mia-special-${course.kode_mk}-${course.kelas}-${index}`,
        kind: tag,
        title: meta || courseLabel,
        course: courseLabel,
        courseIdentity: course.nama_mk,
        date,
        time,
        endTime: miaTime(slot.jam_selesai),
        location: slot.kode_ruang?.trim() || undefined,
        source: "mia",
        url: "https://mia.its.ac.id/presensi/jadwal-perkuliahan",
      });
    });
  }

  const courseById = new Map(
    (attendance?.courses ?? []).map((c) => [String(c.id_kelas), c]),
  );
  for (const item of attendance?.all ?? []) {
    if (!item.meetings || !("Ok" in item.meetings)) continue;
    const meta = courseById.get(item.id_kelas);
    const courseName = meta?.nama_mk ?? item.id_kelas;
    for (const meeting of item.meetings.Ok) {
      const topic =
        (language === "en" ? meeting.topik_kuliah_en : meeting.topik_kuliah) ??
        meeting.topik_kuliah ??
        meeting.topik_kuliah_en;
      const tag = detectExamTag(topic);
      if (!tag) continue;
      const date = miaDate(meeting.tanggal);
      const time = miaTime(meeting.jam_mulai);
      if (!date || !time) continue;
      const key = `${courseName.toLowerCase()}|${date}|${time}`;
      if (seen.has(key)) continue;
      seen.add(key);
      out.push({
        id: `presensi-exam-${item.id_kelas}-${meeting.pertemuan_ke ?? date}-${time}`,
        kind: tag,
        title: topic?.trim() || tag,
        course: courseName,
        courseIdentity: courseName,
        date,
        time,
        endTime: miaTime(meeting.jam_selesai),
        location: meeting.ruangan?.trim() || undefined,
        source: "presensi",
      });
    }
  }

  for (const deadline of deadlines) {
    if (deadline.dateless || deadline.undated) continue;
    const tag = detectExamTag(deadline.title);
    if (!tag) continue;
    const key = `classroom|${deadline.id}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({
      id: `exam-${deadline.id}`,
      kind: tag,
      title: deadline.title,
      course: deadline.course,
      courseIdentity: deadline.courseIdentity ?? deadline.sourceCourse,
      date: deadline.date,
      time: deadline.time,
      source: "classroom",
      url: deadline.url,
      event: deadline,
    });
  }

  return out.sort(
    (a, b) =>
      a.date.localeCompare(b.date) ||
      a.time.localeCompare(b.time) ||
      a.course.localeCompare(b.course),
  );
}

/** Upcoming exams from `today` onward, optionally bounded to `maxDays`. */
export function upcomingExams(
  exams: ExamItem[],
  today: string,
  maxDays?: number,
): ExamItem[] {
  const limit = maxDays !== undefined ? addDays(today, maxDays) : undefined;
  return exams.filter(
    (exam) => exam.date >= today && (!limit || exam.date <= limit),
  );
}

/** Days between two YYYY-MM-DD calendar dates. */
export function daysUntilDate(date: string, today: string): number {
  const target = Date.parse(`${date}T12:00:00Z`);
  const base = Date.parse(`${today}T12:00:00Z`);
  return Math.round((target - base) / 86_400_000);
}

/** Sample exams for browser preview mode. */
export function sampleExams(today: string): ExamItem[] {
  return [
    {
      id: "sample-eas-fd",
      kind: "UAS",
      title: "EAS — Evaluasi Akhir Semester",
      course: "Digital Forensic (T)",
      courseIdentity: "Forensik Digital",
      date: addDays(today, 4),
      time: "09:00",
      endTime: "10:40",
      location: "IF-105B",
      source: "mia",
    },
    {
      id: "sample-eas-ka",
      kind: "UAS",
      title: "Final Exam — Cloud Architecture",
      course: "Cloud Computing (T)",
      courseIdentity: "Komputasi Awan",
      date: addDays(today, 6),
      time: "13:30",
      endTime: "15:10",
      location: "IF-108",
      source: "presensi",
    },
  ];
}
