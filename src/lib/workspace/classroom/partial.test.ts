import { describe, expect, it } from "vitest";
import type { Announcement, ClassroomDeadline, Submission } from "../data";
import type { ClassroomMaterials } from "../materials/materials";
import {
  mergeAnnouncements,
  mergeFinished,
  mergeSubmissions,
  newerMaterials,
} from "./partial";

const status = (id: number, submission: Submission) => ({ id, submission });

const work = (id: number, submission: Submission): ClassroomDeadline => ({
  id,
  title: `Work ${id}`,
  course: "Algorithms",
  dueAt: 1_796_000_000 + id,
  url: `https://classroom.its.ac.id/mod/assign/view.php?id=${id}`,
  kind: "assign",
  submission,
});

const post = (id: number, postedAt: string | null): Announcement => ({
  id,
  title: `Post ${id}`,
  course: "Algorithms",
  url: "",
  postedAt,
});

describe("mergeSubmissions", () => {
  const older = {
    statuses: [status(1, "not_submitted"), status(2, "submitted")],
    undated: [work(8, "not_submitted"), work(9, "draft")],
    complete: true,
  };

  it("takes the newer status and keeps the ones that could not be read", () => {
    const merged = mergeSubmissions(
      { statuses: [status(1, "submitted")], undated: [], complete: false },
      older,
    );
    expect(merged.statuses).toEqual([
      status(1, "submitted"),
      status(2, "submitted"),
    ]);
  });

  it("never replaces a known status with an unknown one", () => {
    const merged = mergeSubmissions(
      {
        statuses: [status(2, "unknown"), status(3, "unknown")],
        undated: [work(9, "unknown")],
        complete: false,
      },
      older,
    );
    expect(merged.statuses).toEqual([
      status(2, "submitted"),
      status(3, "unknown"),
      status(1, "not_submitted"),
    ]);
    expect(merged.undated.map((item) => [item.id, item.submission])).toEqual([
      [9, "draft"],
      [8, "not_submitted"],
    ]);
  });

  it("adds new undated work, keeps the rest and stays incomplete", () => {
    const merged = mergeSubmissions(
      { statuses: [], undated: [work(10, "not_submitted")], complete: false },
      older,
    );
    expect(merged.undated.map((item) => item.id)).toEqual([10, 8, 9]);
    expect(merged.complete).toBe(false);
  });

  it("lets a whole answer stand, so finished undated work goes", () => {
    const whole = { statuses: [], undated: [], complete: true };
    expect(mergeSubmissions(whole, older)).toBe(whole);
  });
});

describe("mergeFinished", () => {
  const older = {
    finished: [work(1, "submitted"), work(2, "not_submitted")],
    complete: true,
  };

  it("keeps work and statuses that could not be read", () => {
    const merged = mergeFinished(
      {
        finished: [work(1, "unknown"), work(3, "submitted")],
        complete: false,
      },
      older,
    );
    expect(merged.finished).toEqual([
      work(1, "submitted"),
      work(3, "submitted"),
      work(2, "not_submitted"),
    ]);
    expect(merged.complete).toBe(false);
  });

  it("keeps older statuses through the pass that has not read them yet", () => {
    const merged = mergeFinished(
      {
        finished: [work(1, "unknown"), work(4, "unknown")],
        complete: true,
        olderPending: true,
      },
      older,
    );
    // Every calendar answered, so work that is not listed is really gone.
    expect(merged.finished).toEqual([work(1, "submitted"), work(4, "unknown")]);
  });

  it("lets a whole answer stand, unknown statuses included", () => {
    const whole = { finished: [work(1, "unknown")], complete: true };
    expect(mergeFinished(whole, older)).toBe(whole);
  });
});

describe("mergeAnnouncements", () => {
  const older = {
    posts: [
      post(5, "2026-12-05T08:00:00+07:00"),
      post(2, "2026-12-01T08:00:00+07:00"),
      post(1, null),
    ],
    coursesChecked: 4,
    complete: true,
  };

  it("adds new posts in order and keeps those of a forum that failed", () => {
    const edited = { ...post(5, "2026-12-05T08:00:00+07:00"), title: "Edited" };
    const merged = mergeAnnouncements(
      {
        posts: [post(6, "2026-12-06T08:00:00+07:00"), edited],
        coursesChecked: 3,
        complete: false,
      },
      older,
    );
    expect(merged.posts.map((item) => item.id)).toEqual([6, 5, 2, 1]);
    expect(merged.posts[1].title).toBe("Edited");
    expect(merged.complete).toBe(false);
  });

  it("lets a whole answer stand, so removed posts go", () => {
    const whole = { posts: [], coursesChecked: 4, complete: true };
    expect(mergeAnnouncements(whole, older)).toBe(whole);
  });
});

describe("newerMaterials", () => {
  /** Course id to the ids of its materials. */
  function list(courses: Record<number, number[]>, complete: boolean) {
    return {
      complete,
      courses: Object.entries(courses).map(([id, materials]) => ({
        id: Number(id),
        name: `Course ${id}`,
        url: "",
        dated: true,
        sections: [
          {
            title: "Week 1",
            url: null,
            materials: materials.map((id) => ({
              id,
              name: `File ${id}`,
              kind: "file" as const,
              url: "",
              fileType: null,
              updatedAt: null,
            })),
          },
        ],
      })),
    } satisfies ClassroomMaterials;
  }
  const older = list({ 1: [10, 11], 2: [20] }, true);

  it("shows an incomplete answer that has a new material", () => {
    const partial = list({ 1: [10, 11, 12] }, false);
    expect(newerMaterials(partial, older)).toBe(partial);
  });

  it("keeps the fuller list when an incomplete answer adds nothing", () => {
    expect(newerMaterials(list({ 1: [10, 11] }, false), older)).toBe(older);
  });

  it("lets a whole answer stand, so removed materials go", () => {
    const whole = list({ 1: [10] }, true);
    expect(newerMaterials(whole, older)).toBe(whole);
  });
});
