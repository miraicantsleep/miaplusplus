import { describe, expect, it } from "vitest";
import {
  assignmentEvents,
  type AgendaEvent,
  type ClassroomTimeline,
} from "../data";
import { dueSoon, rowBadge, stillOpen, submissionBadge } from "./status";

const work = (more: Partial<AgendaEvent>): AgendaEvent => ({
  id: "work",
  kind: "deadline",
  title: "T",
  course: "C",
  date: "2026-12-02",
  time: "12:00",
  ...more,
});

describe("submissionBadge", () => {
  it("only labels statuses Classroom reported", () => {
    expect(submissionBadge("submitted", true)?.label).toBe("Submitted");
    expect(submissionBadge("not_submitted", false)?.tone).toBe("neutral");
    expect(submissionBadge("not_submitted", true)?.tone).toBe("danger");
    expect(submissionBadge("draft", false)?.tone).toBe("warning");
    expect(submissionBadge("unknown", true)).toBeNull();
    expect(submissionBadge("not_applicable", true)).toBeNull();
    expect(submissionBadge(undefined, true)).toBeNull();
  });
});

describe("rowBadge", () => {
  it("keeps only what stands out in a list", () => {
    const badge = (more: Partial<AgendaEvent>, passed: boolean) =>
      rowBadge(work(more), passed)?.label;
    expect(badge({ submission: "submitted" }, false)).toBe("Submitted");
    expect(badge({ submission: "submitted", activity: "quiz" }, true)).toBe(
      "Finished",
    );
    expect(badge({ submission: "draft" }, false)).toBe("Draft, not submitted");
    expect(badge({ submission: "not_submitted" }, true)).toBe("Not submitted");
    expect(badge({ submission: "not_submitted" }, false)).toBeUndefined();
    expect(badge({ submission: "nothing_to_submit" }, true)).toBeUndefined();
    expect(badge({}, true)).toBeUndefined();
  });
});

describe("dueSoon", () => {
  const at = (date: string, time: string) =>
    Date.parse(`${date}T${time}:00+07:00`);

  it("marks the last 24 hours before a deadline", () => {
    const event = work({ submission: "not_submitted" });
    expect(dueSoon(event, at("2026-12-01", "12:00"))).toBe(false);
    expect(dueSoon(event, at("2026-12-01", "12:01"))).toBe(true);
    expect(dueSoon(event, at("2026-12-02", "12:00"))).toBe(true);
    expect(dueSoon(event, at("2026-12-02", "12:01"))).toBe(false);
  });

  it("leaves out work with nothing left to do or no date", () => {
    const now = at("2026-12-02", "08:00");
    expect(dueSoon(work({ submission: "submitted" }), now)).toBe(false);
    expect(dueSoon(work({ submission: "nothing_to_submit" }), now)).toBe(false);
    expect(dueSoon(work({ settled: true }), now)).toBe(false);
    expect(dueSoon(work({ dateless: true }), now)).toBe(false);
  });
});

describe("assignmentEvents merging", () => {
  const base = {
    title: "T",
    course: "C",
    dueAt: 1_796_000_000,
    url: "https://classroom.its.ac.id/mod/assign/view.php?id=3",
    kind: "assign" as const,
  };
  it("applies statuses, then adds undated and finished work once each", () => {
    const events = assignmentEvents(
      {
        deadlines: [{ ...base, id: 1, submission: "unknown" }],
        from: 0,
        through: 0,
        refreshedAt: 0,
      },
      {
        statuses: [{ id: 1, submission: "submitted" }],
        complete: true,
        undated: [
          {
            ...base,
            id: 1_000_000_000_051,
            submission: "not_submitted",
            undated: true,
          },
        ],
      },
      {
        finished: [
          { ...base, id: 2, submission: "submitted" },
          { ...base, id: 1, submission: "submitted" },
        ],
        complete: true,
      },
    );
    expect(events.map((e) => [e.id, e.submission, !!e.undated])).toEqual([
      ["classroom-1", "submitted", false],
      ["classroom-1000000000051", "not_submitted", true],
      ["classroom-2", "submitted", false],
    ]);
  });

  it("marks undated work with no opening date as dateless", () => {
    const events = assignmentEvents(
      { deadlines: [], from: 0, through: 0, refreshedAt: 0 },
      {
        statuses: [],
        complete: true,
        undated: [
          { ...base, id: 51, submission: "not_submitted", undated: true },
          {
            ...base,
            id: 52,
            dueAt: 0,
            submission: "not_submitted",
            undated: true,
            dateless: true,
          },
        ],
      },
    );
    expect(events.map((e) => [e.id, !!e.undated, !!e.dateless])).toEqual([
      ["classroom-51", true, false],
      ["classroom-52", true, true],
    ]);
  });

  it("takes a forum the timeline left out for done, and nothing else", () => {
    const kinds = [
      { id: 61, kind: "forum" as const, submission: "not_applicable" as const },
      { id: 62, kind: "forum" as const, submission: "not_applicable" as const },
      { id: 63, kind: "assign" as const, submission: "not_submitted" as const },
      { id: 64, kind: "assign" as const, submission: "draft" as const },
      { id: 65, kind: "quiz" as const, submission: "unknown" as const },
    ].map((item) => ({ ...base, ...item }));
    const events = assignmentEvents(
      { deadlines: [kinds[0]], from: 0, through: 0, refreshedAt: 0 },
      null,
      { finished: kinds, complete: true },
    );
    expect(events.map((e) => [e.id, stillOpen(e)])).toEqual([
      // Still on the timeline, so Classroom still asks for it.
      ["classroom-61", true],
      ["classroom-62", false],
      // Classroom also hides work it only counts as viewed.
      ["classroom-63", true],
      ["classroom-64", true],
      ["classroom-65", true],
    ]);
  });

  it("works with only the timeline", () => {
    const events = assignmentEvents({
      deadlines: [{ ...base, id: 5, submission: "unknown" }],
      from: 0,
      through: 0,
      refreshedAt: 0,
    });
    expect(events[0].submission).toBe("unknown");
  });
});

describe("assignmentEvents", () => {
  it("carries the activity kind and submission onto events", () => {
    const timeline: ClassroomTimeline = {
      deadlines: [
        {
          id: 7,
          title: "Quiz 1",
          course: "Stats",
          dueAt: 1_796_000_000,
          url: "https://classroom.its.ac.id/mod/quiz/view.php?id=3",
          kind: "quiz",
          submission: "not_applicable",
        },
      ],
      from: 0,
      through: 0,
      refreshedAt: 0,
    };
    const [event] = assignmentEvents(timeline);
    expect(event.id).toBe("classroom-7");
    expect(event.activity).toBe("quiz");
    expect(event.submission).toBe("not_applicable");
    expect(stillOpen(event)).toBe(true);
    expect(stillOpen({ ...event, submission: "submitted" })).toBe(false);
  });
});
