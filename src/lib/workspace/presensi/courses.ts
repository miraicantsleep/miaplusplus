import type { SwitcherCourse } from "$lib/components/course/CourseSwitcher.svelte";
import { courseKey } from "$lib/components/course/key";
import {
  classEvents,
  eventTimestamp,
  lecturerName,
  mondayOf,
  type AgendaEvent,
  type AttendanceCourse,
} from "../data";
import { courseOf } from "../format";
import { matchCourse } from "../schedule/semester";
import type { Workspace } from "../workspace.svelte";
import { meetingMarks } from "./meetings";
import { attendedShare } from "./presensi";

export function courseHref(course: Pick<AttendanceCourse, "id_kelas">): string {
  return `/presensi/${encodeURIComponent(course.id_kelas)}`;
}

/** Every course's page, for the switcher in each one's heading. */
export function switcherCourses(ws: Workspace): SwitcherCourse[] {
  return (ws.attendanceCourses ?? []).map((course) => ({
    href: courseHref(course),
    title: ws.attendanceName(course).title,
    name: course.nama_mk,
  }));
}

/**
 * How a course stands: its totals from MIA, the share attended, how many
 * meetings may still be missed and its semester meeting by meeting. The list
 * and the course's own page both show it from here.
 */
export function courseStanding(ws: Workspace, course: AttendanceCourse) {
  const id = String(course.id_kelas);
  const totals = ws.attendanceDetail(id);
  const stats = totals?.stats;
  return {
    totals,
    stats,
    share: stats && attendedShare(stats),
    risk: ws.attendanceRisks.find((item) => item.course === course)?.risk,
    marks: meetingMarks(
      { meetings: ws.meetings(id), stats, planned: ws.plannedMeetings(id) },
      ws.today,
    ),
  };
}

export type ClassInfo = { weekly: AgendaEvent[]; lecturers: string[] };

/** When and where a class meets in a usual week, and who teaches it. */
export function classInfo(ws: Workspace, course: AttendanceCourse): ClassInfo {
  const timetable = matchCourse(course, ws.courses ?? []);
  // Without what is moved this once. Only the samples have classes and no
  // timetable behind them.
  const weekly = ws.courses
    ? classEvents(
        timetable ? [{ ...timetable, jadwal_khusus: [] }] : [],
        ws.today,
      )
    : ws.classes.filter(
        (event) =>
          courseKey(courseOf(event)) === courseKey(course.nama_mk) &&
          mondayOf(event.date) === mondayOf(ws.today),
      );
  return {
    weekly: weekly.sort((a, b) => eventTimestamp(a) - eventTimestamp(b)),
    lecturers: [
      ...new Set((timetable?.pengajar ?? []).map(lecturerName).filter(Boolean)),
    ],
  };
}
