import { readFileSync, writeFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  classEntries,
  deadlineEntries,
  timetableSlots,
} from "../calendar/entries";
import { CourseNames } from "../classroom/course-names";
import {
  assignmentEvents,
  classEvents,
  jakartaToday,
  type ClassroomCourse,
  type ClassroomFinished,
  type ClassroomSubmissions,
  type ClassroomTimeline,
  type MiaCourse,
} from "../data";
import type { Language } from "../../i18n/messages";
import type { ClassroomMaterials } from "../materials/materials";
import {
  backgroundConfig,
  backgroundCourseNames,
  type BackgroundConfig,
} from "./background";
import {
  materialIds,
  newMaterialNotices,
  noticeId,
  plannedNotices,
} from "./notify";

/**
 * Android's background check plans reminders in Rust from what the app
 * hands it (src-tauri/src/auth/background.rs). Both sides are held to the
 * same fixture: this test checks that the app plans what the fixture
 * expects, and the Rust test checks that the background check does too.
 * Regenerate after a deliberate change with WRITE_BACKGROUND_FIXTURE=1.
 */
const path = new URL(
  "../../../../src-tauri/tests/fixtures/background-plan.json",
  import.meta.url,
);

type Fixture = {
  now: number;
  language: Language;
  courses: MiaCourse[];
  classroomCourses: ClassroomCourse[];
  timeline: ClassroomTimeline;
  submissions: ClassroomSubmissions;
  /** Read by the app only: the background check never asks for it. */
  finished: ClassroomFinished;
  materials: ClassroomMaterials;
  seen: number[];
  config?: BackgroundConfig;
  expected?: unknown;
};

const fixture: Fixture = JSON.parse(readFileSync(path, "utf8"));
const prefs = {
  enabled: true,
  classes: true,
  deadlines: true,
  materials: true,
};

/** What the app plans from the fixture, the way the workspace does. */
function appPlan() {
  const { now, language } = fixture;
  const names = new CourseNames(fixture.courses, fixture.classroomCourses);
  const events = [
    ...assignmentEvents(
      fixture.timeline,
      fixture.submissions,
      fixture.finished,
    ).filter((event) => !event.dateless),
    ...classEvents(fixture.courses, jakartaToday(new Date(now)), 2),
  ].map((event) => names.event(language, event));
  const reminders = plannedNotices(events, now, prefs, language);
  const seen = new Set(fixture.seen);
  const notices = newMaterialNotices(
    fixture.materials,
    seen,
    now,
    new Set(),
    prefs,
    {
      language,
      courseName: (course) => names.classroomName(language, course.name),
    },
  ).map((notice) => ({ id: noticeId(notice.key), ...notice }));
  const config = backgroundConfig({
    user: "5025211000",
    language,
    prefs,
    courseNames: backgroundCourseNames(
      [
        ...fixture.classroomCourses.map((course) => course.name),
        ...fixture.timeline.deadlines.map((item) => item.course),
        ...fixture.materials.courses.map((course) => course.name),
      ],
      (name) => names.classroomName(language, name),
    ),
    seen,
    calendar: { deadlines: true },
  });
  const from = Date.parse(`${jakartaToday(new Date(now))}T00:00:00+07:00`);
  return {
    config,
    expected: {
      reminders,
      notices,
      seen: [...new Set([...fixture.seen, ...materialIds(fixture.materials)])],
      calendar: {
        from,
        classes: classEntries(events, [], from),
        slots: timetableSlots(fixture.courses),
        deadlines: deadlineEntries(events, from, language),
      },
    },
  };
}

describe("background check fixture", () => {
  const plan = appPlan();
  if (process.env.WRITE_BACKGROUND_FIXTURE)
    writeFileSync(
      path,
      JSON.stringify({ ...fixture, ...plan }, null, 2) + "\n",
      "utf8",
    );

  it("matches what the app plans", () => {
    expect(fixture.config).toEqual(plan.config);
    // As JSON, which has no undefined.
    expect(fixture.expected).toEqual(JSON.parse(JSON.stringify(plan.expected)));
  });

  it("covers every kind of reminder and notice", () => {
    const { reminders, notices } = plan.expected;
    expect(reminders.some((item) => item.key.startsWith("mia-"))).toBe(true);
    expect(reminders.some((item) => item.key.includes("-dated-"))).toBe(true);
    expect(
      reminders.filter((item) => item.key.startsWith("classroom-")).length,
    ).toBeGreaterThan(2);
    expect(notices.map((item) => item.body)).toEqual([
      "Slides 2 and 2 more",
      "Jadwal and Panduan",
      "Syllabus",
    ]);
  });
});
