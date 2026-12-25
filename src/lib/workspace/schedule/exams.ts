import {
  addDays,
  daysBetween,
  jakartaToday,
  miaDate,
  miaTime,
  timetableUrl,
  type AgendaEvent,
  type Attendance,
  type MiaCourse,
} from "../data";
import { isFinished } from "../assignments/status";
import { classTitle, localizedName } from "../classroom/course-names";
import type { Language } from "../../i18n/messages";
import { matchCourse } from "./semester";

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
/** Classroom work about an exam: its outline, practice or answers. Not
 *  "review", which a real exam can have in its title. */
const preparationPattern =
  /\b(kisi(\W*kisi|2)|latihan|pembahasan|persiapan)\b/i;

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
 * 3) Classroom deadlines whose title explicitly names UTS/ETS/UAS/EAS/Exam,
 *    unless the student has handed it in or it only prepares for the exam
 *
 * An exam that both MIA and Presensi list is one row.
 */
export function collectExams(input: {
  courses: MiaCourse[];
  attendance: Attendance | null;
  deadlines: AgendaEvent[];
  language: Language;
}): ExamItem[] {
  const { courses, attendance, deadlines, language } = input;
  const out: ExamItem[] = [];
  const classId = (course: MiaCourse) => `${course.kode_mk}|${course.kelas}`;
  const label = (course: MiaCourse) =>
    classTitle(
      localizedName(language, course.nama_mk, course.nama_mk_en),
      course.kelas,
    );

  const sessions = new Map<string, ExamItem[]>();
  /**
   * Adds a row, or fills in the one a class already has at that start: MIA's
   * dated entry rarely says what it is for, while the meeting's topic does.
   * A second room from MIA stays a row of its own.
   */
  const add = (id: string, item: ExamItem) => {
    const key = `${id}|${item.date}|${item.time}`;
    const rows = sessions.get(key) ?? [];
    sessions.set(key, rows);
    for (const row of rows) {
      if (row.kind === "Special") row.kind = item.kind;
      if (row.title === row.course) row.title = item.title;
      row.endTime ??= item.endTime;
      row.location ??= item.location;
    }
    const secondRoom =
      item.source === "mia" &&
      !!item.location &&
      rows.every((row) => row.location !== item.location);
    if (rows.length && !secondRoom) return;
    rows.push(item);
    out.push(item);
  };

  for (const course of courses) {
    const courseLabel = label(course);
    course.jadwal_khusus.forEach((slot, index) => {
      const date = miaDate(slot.tanggal);
      const time = miaTime(slot.jam_mulai);
      if (!date || !time) return;
      const meta = [slot.jenis, slot.keterangan, slot.topik]
        .filter(Boolean)
        .join(" ")
        .trim();
      const tag = detectExamTag(meta) ?? "Special";
      add(classId(course), {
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
        url: timetableUrl,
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
    const course = meta && matchCourse(meta, courses);
    for (const meeting of item.meetings.Ok) {
      // Either topic can name the exam, whichever language is on screen.
      const tag =
        detectExamTag(meeting.topik_kuliah) ??
        detectExamTag(meeting.topik_kuliah_en);
      if (!tag) continue;
      const date = miaDate(meeting.tanggal);
      const time = miaTime(meeting.jam_mulai);
      if (!date || !time) continue;
      add(course ? classId(course) : item.id_kelas, {
        id: `presensi-exam-${item.id_kelas}-${date}-${time}`,
        kind: tag,
        title: localizedName(
          language,
          meeting.topik_kuliah,
          meeting.topik_kuliah_en,
          tag,
        ),
        course: course
          ? label(course)
          : classTitle(courseName, meta?.nama_kelas),
        courseIdentity: course?.nama_mk ?? courseName,
        date,
        time,
        endTime: miaTime(meeting.jam_selesai),
        location: meeting.ruangan?.trim() || undefined,
        source: "presensi",
      });
    }
  }

  const seen = new Set<string>();
  for (const deadline of deadlines) {
    if (deadline.dateless || deadline.undated || isFinished(deadline)) continue;
    const tag = detectExamTag(deadline.title);
    if (!tag || preparationPattern.test(deadline.title)) continue;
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

/** Whether it has ended, or for Classroom work, was due. One whose end nobody
 *  gives lasts all day. */
export function examOver(exam: ExamItem, now: number): boolean {
  const end = exam.endTime ?? (exam.event && exam.time);
  return end
    ? Date.parse(`${exam.date}T${end}:00+07:00`) < now
    : exam.date < jakartaToday(new Date(now));
}

/** Three days or less to go: worth the accent. */
export function examSoon(date: string, today: string): boolean {
  return daysBetween(today, date) <= 3;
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
