import { describe, expect, it } from "vitest";
import type { AttendanceCourse, Meeting } from "../data";
import {
  latestMeetings,
  meetingMarks,
  meetingRuns,
  meetingStatus,
} from "./meetings";

const today = "2026-12-25";
const meeting = (
  pertemuan_ke: number,
  jenis_hadir: string | null = null,
  tanggal: string | null = null,
): Meeting => ({
  pertemuan_ke,
  jenis_hadir,
  tanggal,
  jam_mulai: null,
  jam_selesai: null,
  topik_kuliah: null,
  topik_kuliah_en: null,
  ruangan: null,
  dosen: null,
});
/** "H" for each recorded meeting, "-" for each still to come. */
const semester = (codes: string) =>
  [...codes].map((code, index) =>
    meeting(index + 1, code === "-" ? null : code, "2026-12-28"),
  );
/** Each run as its status and the numbers in it. */
const shown = (meetings: Meeting[]) =>
  meetingRuns(meetings, today).map(
    (run) =>
      `${run.status} ${run.meetings.map((item) => item.pertemuan_ke).join(",")}`,
  );

describe("meetingStatus", () => {
  it("reads MIA's codes", () => {
    expect(
      ["H", "I", "S", "A"].map((code) =>
        meetingStatus(meeting(1, code), today),
      ),
    ).toEqual(["present", "excused", "sick", "absent"]);
  });
  it("tells a meeting still to come from one nobody recorded", () => {
    expect(meetingStatus(meeting(1, null, "2026-12-24"), today)).toBe(
      "unrecorded",
    );
    expect(meetingStatus(meeting(1, null, today), today)).toBe("upcoming");
    expect(meetingStatus(meeting(1), today)).toBe("upcoming");
  });
  it("never calls a code it does not know still to come", () => {
    expect(meetingStatus(meeting(1, "X", "2026-12-28"), today)).toBe(
      "unrecorded",
    );
  });
});

describe("meetingMarks", () => {
  /** One letter a mark: what a row of them shows. */
  const drawn = (marks: ReturnType<typeof meetingMarks>) =>
    marks.map(({ status }) => (status === "upcoming" ? "-" : status[0]));

  it("draws every planned meeting in order, the ones not listed yet too", () => {
    const marks = meetingMarks(
      { meetings: semester("HHAHI"), stats: null, planned: 8 },
      today,
    );
    expect(drawn(marks).join("")).toBe("ppape---");
    expect(marks.map(({ number }) => number)).toEqual([1, 2, 3, 4, 5, 6, 7, 8]);
  });
  it("keeps MIA's own numbers and counts on from the last one", () => {
    const marks = meetingMarks(
      {
        meetings: [meeting(1, "H"), meeting(3, "A")],
        stats: null,
        planned: 4,
      },
      today,
    );
    expect(marks.map(({ number }) => number)).toEqual([1, 3, 4, 5]);
  });
  it("draws the totals when the meetings did not load, without numbers", () => {
    const marks = meetingMarks(
      {
        meetings: null,
        stats: { hadir: 2, izin: 1, sakit: 1, alpa: 1 },
        planned: 7,
      },
      today,
    );
    expect(marks.map(({ status }) => status)).toEqual([
      "present",
      "present",
      "excused",
      "sick",
      "absent",
      "upcoming",
      "upcoming",
    ]);
    expect(marks.every(({ number }) => number === undefined)).toBe(true);
  });
  it("never hides a meeting beyond the plan", () => {
    expect(
      meetingMarks(
        { meetings: semester("HHHH"), stats: null, planned: 2 },
        today,
      ),
    ).toHaveLength(4);
  });
});

describe("meetingRuns", () => {
  it("folds what was attended before the last three recorded, and what is still to come", () => {
    expect(shown(semester("HHHIHHHHHHH-----"))).toEqual([
      "present 1,2,3",
      "excused 4",
      "present 5,6,7,8",
      "present 9",
      "present 10",
      "present 11",
      "upcoming 12,13,14,15,16",
    ]);
  });
  it("shows every meeting while only a few are recorded", () => {
    expect(shown(semester("HHH-"))).toEqual([
      "present 1",
      "present 2",
      "present 3",
      "upcoming 4",
    ]);
  });
  it("keeps the last three recorded in view when one in between is not", () => {
    const meetings = semester("HHHHHH");
    meetings[4] = meeting(5, null, "2026-12-01");
    expect(shown(meetings)).toEqual([
      "present 1,2",
      "present 3",
      "present 4",
      "unrecorded 5",
      "present 6",
    ]);
  });
  it("says nothing for a class without meetings", () => {
    expect(meetingRuns([], today)).toEqual([]);
  });
});

describe("latestMeetings", () => {
  const course = (id_kelas: string) =>
    ({ id_kelas, nama_mk: id_kelas }) as AttendanceCourse;
  /** Each meeting as its course, number and status. */
  const latest = (
    courses: Record<string, Meeting[] | null>,
    count = 5,
  ): string[] =>
    latestMeetings(
      Object.entries(courses).map(([id, meetings]) => ({
        course: course(id),
        meetings,
      })),
      today,
      count,
    ).map(
      (item) =>
        `${item.course.id_kelas} ${item.meeting.pertemuan_ke} ${item.status}`,
    );

  it("puts every course's meetings in one order, newest first", () => {
    expect(
      latest({
        a: [meeting(1, "H", "2026-12-14"), meeting(2, "A", "2026-12-21")],
        b: [meeting(7, "I", "2026-12-23"), meeting(6, "H", "16-12-2026")],
      }),
    ).toEqual(["b 7 excused", "a 2 absent", "b 6 present", "a 1 present"]);
  });

  it("goes by the time within a day", () => {
    const at = (time: string | null, number: number) => ({
      ...meeting(number, "H", "2026-12-21"),
      jam_mulai: time,
    });
    expect(
      latest({ a: [at("7:30:00", 1)], b: [at("13.00", 2)], c: [at(null, 3)] }),
    ).toEqual(["b 2 present", "a 1 present", "c 3 present"]);
  });

  it("shows one that passed without a record, and none still to come", () => {
    expect(
      latest({
        a: [
          meeting(3, null, "2026-12-24"),
          meeting(4, null, today),
          meeting(5, null, "2026-12-31"),
        ],
      }),
    ).toEqual(["a 3 unrecorded"]);
  });

  it("leaves out what has no date and courses without meetings", () => {
    expect(latest({ a: [meeting(1, "H")], b: null, c: [] })).toEqual([]);
  });

  it("stops at the count asked for", () => {
    expect(latest({ a: semester("HHHHH") }, 2)).toHaveLength(2);
  });
});
