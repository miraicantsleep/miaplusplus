import { describe, expect, it } from "vitest";
import { skemSample, type SkemProgress, type SkemSemester } from "../data";
import {
  applicationNeed,
  creditProgress,
  pendingApplications,
  skemSource,
  upcoming,
} from "./skem";

const semester = (
  number: number,
  status: SkemSemester["status"],
): SkemSemester => ({ semester: number, status });

describe("SKEM applications", () => {
  it("does not ask for a semester that has not come yet", () => {
    expect(upcoming(semester(6, "not_started"), 5)).toBe(true);
    expect(upcoming(semester(5, "not_started"), 5)).toBe(false);
    expect(upcoming(semester(6, "in_review"), 5)).toBe(false);
    // Kemahasiswaan did not say which semester it is, so nothing is ruled out.
    expect(upcoming(semester(6, "not_started"), null)).toBe(false);
  });

  it("marks what still has to be sent and what came back", () => {
    expect(applicationNeed(semester(4, "not_started"), 5)).toBe("warning");
    expect(applicationNeed(semester(5, "not_submitted"), 5)).toBe("warning");
    expect(applicationNeed(semester(3, "returned"), 5)).toBe("danger");
    expect(applicationNeed(semester(3, "incomplete"), 5)).toBe("danger");
    for (const status of ["approved", "in_review", "unavailable"] as const)
      expect(applicationNeed(semester(2, status), 5)).toBeNull();
    expect(applicationNeed(semester(6, "not_started"), 5)).toBeNull();
  });

  it("counts the semesters it marks as still to be sent", () => {
    const skem = {
      currentSemester: 5,
      semesters: [
        semester(3, "returned"),
        semester(4, "not_started"),
        semester(5, "not_submitted"),
        semester(6, "not_started"),
      ],
    } as SkemProgress;
    expect(pendingApplications(skem)).toBe(2);
    expect(pendingApplications(skemSample)).toBe(1);
    expect(pendingApplications({ ...skem, semesters: undefined })).toBe(0);
  });
});

describe("creditProgress", () => {
  it("measures the credits against the target", () => {
    expect(creditProgress(skemSample)).toEqual({ left: 37.5, percent: 75 });
    expect(creditProgress({ ...skemSample, credits: 162 })).toEqual({
      left: 0,
      percent: 100,
    });
  });

  it("says nothing with only one of the two", () => {
    expect(creditProgress(null)).toBeNull();
    expect(creditProgress({ ...skemSample, credits: null })).toBeNull();
    expect(creditProgress({ ...skemSample, target: null })).toBeNull();
    // Nothing earned yet is still a number to show.
    expect(creditProgress({ ...skemSample, credits: 0 })?.left).toBe(150);
  });
});

describe("skemSource", () => {
  const ws = {
    demo: false,
    skem: { data: null, error: "" },
    skemState: "connected",
  };

  it("is on its way until Kemahasiswaan answers or fails", () => {
    expect(skemSource(ws)).toEqual({ data: null, loading: true });
    expect(skemSource({ ...ws, skemState: undefined }).loading).toBe(true);
    expect(skemSource({ ...ws, skemState: "failed" }).loading).toBe(false);
    expect(
      skemSource({ ...ws, skem: { data: null, error: "No." } }).loading,
    ).toBe(false);
  });

  it("keeps showing what it has, and the sample without an account", () => {
    const skem = { data: skemSample, error: "No." };
    expect(skemSource({ ...ws, skem })).toEqual({
      data: skemSample,
      loading: false,
    });
    expect(skemSource({ ...ws, demo: true }).data).toBe(skemSample);
  });
});
