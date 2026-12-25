import type { Message } from "$lib/i18n/messages";
import {
  miaDate,
  miaTime,
  type AttendanceCourse,
  type AttendanceStats,
  type Meeting,
} from "../data";
import { semesterMeetings } from "./presensi";

/** What became of a meeting for the student, or that it is still ahead. */
export type MeetingStatus =
  "present" | "excused" | "sick" | "absent" | "upcoming" | "unrecorded";

export const statusLabels: Record<MeetingStatus, Message> = {
  present: "Present",
  excused: "Excused",
  sick: "Sick",
  absent: "Absent",
  upcoming: "Still to come",
  unrecorded: "Not recorded",
};

const recorded: Record<string, MeetingStatus> = {
  H: "present",
  I: "excused",
  S: "sick",
  A: "absent",
};

export function meetingStatus(meeting: Meeting, today: string): MeetingStatus {
  if (meeting.jenis_hadir) return recorded[meeting.jenis_hadir] ?? "unrecorded";
  const date = miaDate(meeting.tanggal);
  return !date || date >= today ? "upcoming" : "unrecorded";
}

/** One meeting of a course, among all it plans for the semester. */
export type MeetingMark = { number?: number; status: MeetingStatus };

/**
 * A course's semester, one mark for each planned meeting: what became of it,
 * or that it is still ahead. Without the meetings themselves, the totals
 * still say how many there are of each, but not which: no mark has a number.
 */
export function meetingMarks(
  course: {
    meetings: Meeting[] | null | undefined;
    stats: AttendanceStats | null | undefined;
    planned?: number;
  },
  today: string,
): MeetingMark[] {
  const { meetings, stats } = course;
  const planned = semesterMeetings(course.planned, meetings?.length);
  const counted = [
    ["present", stats?.hadir],
    ["excused", stats?.izin],
    ["sick", stats?.sakit],
    ["absent", stats?.alpa],
  ] as const;
  const marks: MeetingMark[] = meetings?.length
    ? meetings.map((meeting, index) => ({
        number: meeting.pertemuan_ke ?? index + 1,
        status: meetingStatus(meeting, today),
      }))
    : counted.flatMap(([status, count]) =>
        Array.from({ length: count ?? 0 }, () => ({ status })),
      );
  while (marks.length < planned) {
    const last = marks.at(-1)?.number;
    marks.push({ number: last && last + 1, status: "upcoming" });
  }
  return marks;
}

/** Meetings in a row that went the same way; more than one share a line. */
export type MeetingRun = {
  status: MeetingStatus;
  meetings: Meeting[];
  folds: boolean;
};

/** Recorded meetings that stay in view however they went. */
const latest = 3;

/**
 * A class's meetings with the ones that need no look folded into runs: those
 * attended before the latest few, and those still to come. An absence always
 * stands on its own.
 */
export function meetingRuns(meetings: Meeting[], today: string): MeetingRun[] {
  const inView = new Set(
    meetings.filter((meeting) => meeting.jenis_hadir).slice(-latest),
  );
  const runs: MeetingRun[] = [];
  for (const meeting of meetings) {
    const status = meetingStatus(meeting, today);
    const folds =
      status === "upcoming" || (status === "present" && !inView.has(meeting));
    const last = runs.at(-1);
    if (folds && last?.folds && last.status === status)
      last.meetings.push(meeting);
    else runs.push({ status, meetings: [meeting], folds });
  }
  return runs;
}

/** One course's meeting, among those of the others. */
export type LatestMeeting = {
  course: AttendanceCourse;
  meeting: Meeting;
  status: MeetingStatus;
};

/** The last meetings held in any course, newest first. */
export function latestMeetings(
  courses: { course: AttendanceCourse; meetings: Meeting[] | null }[],
  today: string,
  count: number,
): LatestMeeting[] {
  const held = ({ meeting }: LatestMeeting) =>
    `${miaDate(meeting.tanggal)} ${miaTime(meeting.jam_mulai) ?? ""}`;
  return courses
    .flatMap(({ course, meetings }) =>
      (meetings ?? []).map((meeting) => ({
        course,
        meeting,
        status: meetingStatus(meeting, today),
      })),
    )
    .filter(
      ({ meeting, status }) =>
        status !== "upcoming" && miaDate(meeting.tanggal),
    )
    .sort((a, b) => held(b).localeCompare(held(a)))
    .slice(0, count);
}
