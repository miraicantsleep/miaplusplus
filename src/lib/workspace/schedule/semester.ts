import { courseKey } from "../../components/course/key";
import { translate, type Language } from "../../i18n/messages";
import { localizedName } from "../classroom/course-names";
import {
  addDays,
  classEvents,
  classUrl,
  miaDate,
  miaTime,
  mondayOf,
  type AgendaEvent,
  type AttendanceCourse,
  type Meeting,
  type MiaCourse,
} from "../data";
import { meetingStatus, statusLabels } from "../presensi/meetings";

/** One class's Presensi entry: its meetings and the lecturers' plan. */
export type CoursePresensi = {
  course: AttendanceCourse;
  meetings: Meeting[] | null;
  planned?: number;
};

/** Lecture weeks in an ITS semester. */
const semesterWeeks = 16;

const sameName = (a: string | null | undefined, b: string | null | undefined) =>
  (a ?? "").trim().toLowerCase() === (b ?? "").trim().toLowerCase();

/** The Presensi class for a timetable course: same course name, and the
 *  same class letter when more than one class shares the name. */
export function matchPresensi(
  course: MiaCourse,
  presensi: CoursePresensi[],
): CoursePresensi | undefined {
  const key = courseKey(course.nama_mk);
  const named = presensi.filter(
    (item) => courseKey(item.course.nama_mk) === key,
  );
  return (
    named.find((item) => sameName(item.course.nama_kelas, course.kelas)) ??
    (named.length === 1 ? named[0] : undefined)
  );
}

/** The timetable course for a Presensi class, by the same rule. */
export function matchCourse(
  presensi: AttendanceCourse,
  courses: MiaCourse[],
): MiaCourse | undefined {
  const key = courseKey(presensi.nama_mk);
  const named = courses.filter((course) => courseKey(course.nama_mk) === key);
  return (
    named.find((course) => sameName(course.kelas, presensi.nama_kelas)) ??
    (named.length === 1 ? named[0] : undefined)
  );
}

const weekday = (date: string) => new Date(`${date}T12:00:00Z`).getUTCDay();

/**
 * Classes for the whole semester. `current` is MIA's timetable placed on
 * this week (with its dated changes), as `classEvents` gives it.
 *
 * Earlier weeks come from Presensi, as the meetings really happened (moved
 * classes, missed weeks, attendance). Later weeks repeat the weekly
 * timetable for the meetings still planned, up to the last lecture week. A
 * course Presensi does not know repeats its timetable over the semester
 * instead.
 *
 * MIA keeps the weekly timetable after the last lecture week, so outside the
 * lecture weeks this week has only its dated classes and those Presensi has a
 * meeting for.
 *
 * `presensi` is null until Presensi has loaded; earlier weeks stay empty
 * until then rather than showing a guess that changes.
 */
export function semesterClasses({
  courses,
  current,
  presensi,
  today,
  teachingWeek,
  language,
}: {
  courses: MiaCourse[];
  current: AgendaEvent[];
  presensi: CoursePresensi[] | null;
  today: string;
  teachingWeek: number | null;
  language?: Language;
}): AgendaEvent[] {
  const monday = mondayOf(today);
  const nextMonday = addDays(monday, 7);
  const past: AgendaEvent[] = [];
  const future: AgendaEvent[] = [];
  /** Weekly classes of this week that do not take place. */
  const ended = new Set<string>();
  const lectures =
    teachingWeek == null || (teachingWeek > 0 && teachingWeek <= semesterWeeks);
  /** Lecture weeks before and after this one, when MIA reports the week. */
  const weeksBefore = teachingWeek && teachingWeek > 0 ? teachingWeek - 1 : 0;
  // Unknown week (not loaded): still look one week ahead, so Today finds
  // Monday on a Sunday. Outside the lecture period (week 0): nothing.
  const weeksAfter =
    teachingWeek == null
      ? 1
      : teachingWeek > 0
        ? Math.max(0, semesterWeeks - teachingWeek)
        : 0;

  for (const course of courses) {
    const prefix = `mia-${course.kode_mk}-${course.kelas}-`;
    // This week's timetable before its dated changes: a room change replaces
    // the class in `current`, but every other week keeps the usual one.
    const slots = classEvents([{ ...course, jadwal_khusus: [] }], today);
    const sample = current.find((event) => event.id.startsWith(prefix));
    const match = presensi ? matchPresensi(course, presensi) : undefined;
    const meetings = match?.meetings ?? null;

    if (!lectures)
      for (const event of current)
        if (
          event.id.startsWith(`${prefix}recurring-`) &&
          !meetings?.some((meeting) => miaDate(meeting.tanggal) === event.date)
        )
          ended.add(event.id);

    // Earlier weeks.
    if (meetings) {
      meetings.forEach((meeting, index) => {
        const date = miaDate(meeting.tanggal);
        if (!date || date >= monday) return;
        const slot = slots.find((item) => weekday(item.date) === weekday(date));
        const time = miaTime(meeting.jam_mulai) ?? slot?.time;
        if (!time) return;
        const endTime = miaTime(meeting.jam_selesai) ?? slot?.endTime;
        const number = meeting.pertemuan_ke ?? index + 1;
        const topic = localizedName(
          language ?? "id",
          meeting.topik_kuliah,
          meeting.topik_kuliah_en,
        );
        past.push({
          id: `${prefix}meeting-${number}-${index}`,
          kind: "class",
          title: course.nama_mk,
          course: sample?.course ?? course.kode_mk,
          courseCode: course.kode_mk,
          classLetter: course.kelas,
          date,
          time,
          endTime,
          location: meeting.ruangan?.trim() || slot?.location,
          lecturers: meeting.dosen?.trim()
            ? [meeting.dosen.trim()]
            : sample?.lecturers,
          url: match ? classUrl(match.course) : sample?.url,
          description:
            translate(language ?? "en", "Meeting {number}: {status}.", {
              number,
              status: translate(
                language ?? "en",
                statusLabels[meetingStatus(meeting, today)],
              ),
            }) + (topic ? ` ${topic}` : ""),
        });
      });
    } else if (presensi) {
      for (let week = 1; week <= weeksBefore; week++)
        for (const slot of slots)
          past.push({
            ...slot,
            id: `${slot.id}-w-${week}`,
            date: addDays(slot.date, -7 * week),
          });
    }

    // Later weeks: the meetings still planned, or the rest of the semester.
    // The plan counts meetings, not weeks, so it can end a class early but
    // not extend it: the class may meet twice a week or be behind its plan.
    let remaining = weeksAfter;
    if (meetings) {
      const plan = match?.planned ?? 0;
      const planned = Math.max(plan, meetings.length);
      const held = meetings.filter((meeting) => {
        const date = miaDate(meeting.tanggal);
        return date ? date < nextMonday : !!meeting.jenis_hadir;
      }).length;
      const left = Math.max(0, planned - held);
      // A plan of 16 or less for two classes a week counts weeks instead,
      // so it cannot say how many are left.
      const countsWeeks = slots.length > 1 && plan > 0 && plan <= semesterWeeks;
      // Without a plan, and with no meeting still ahead in MIA, the lecture
      // weeks that are left are all there is to go by.
      const known = plan > 0 || left > 0;
      if (known && teachingWeek == null) remaining = left;
      else if (known && !countsWeeks) remaining = Math.min(left, weeksAfter);
    }
    for (let week = 1; week <= remaining; week++)
      for (const slot of slots)
        future.push({
          ...slot,
          id: `${slot.id}-w${week}`,
          date: addDays(slot.date, 7 * week),
        });
  }

  // A dated change in MIA's timetable replaces the regular class at the same
  // start; a Presensi meeting stands for a dated change in an earlier week.
  const seen = new Set<string>();
  return [...past, ...current, ...future]
    .filter((event) => {
      if (ended.has(event.id)) return false;
      const key = `${event.course}|${event.date}|${event.time}`;
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    })
    .sort((a, b) => `${a.date}T${a.time}`.localeCompare(`${b.date}T${b.time}`));
}
