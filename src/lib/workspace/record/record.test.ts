import { describe, expect, it } from "vitest";
import { currentSks, ipsSummary, progress } from "./record";

describe("currentSks", () => {
  it("adds the timetable's credit load", () => {
    expect(currentSks([{ sks: 3 }, { sks: 4 }, { sks: null }, {}])).toBe(7);
    expect(currentSks([{ sks: -2 }, { sks: 3 }])).toBe(3);
    expect(currentSks(null)).toBe(0);
  });
});

describe("progress", () => {
  it("says how much is left and how far along it is", () => {
    expect(progress(129, 144)).toEqual({ left: 15, percent: 90 });
    expect(progress(112.5, 150)).toEqual({ left: 37.5, percent: 75 });
  });

  it("stops at the target", () => {
    expect(progress(144, 144)).toEqual({ left: 0, percent: 100 });
    expect(progress(160, 144)).toEqual({ left: 0, percent: 100 });
  });

  it("does not read 100% while something is missing", () => {
    expect(progress(149.5, 150)).toEqual({ left: 0.5, percent: 99 });
  });

  it("leaves no float noise", () => {
    expect(progress(127.02, 150).left).toBe(22.98);
  });
});

describe("ipsSummary", () => {
  it("compares the latest semester with the one before it", () => {
    const summary = ipsSummary([
      { term: 1, ips: 3.4 },
      { term: 2, ips: 3.71 },
      { term: 3, ips: 3.51 },
    ]);
    expect(summary?.latest.term).toBe(3);
    expect(summary?.previous?.term).toBe(2);
    expect(summary?.change).toBe(-0.2);
  });

  it("takes the most recent of equal bests and the first of equal lowests", () => {
    const summary = ipsSummary([
      { term: 1, ips: 3 },
      { term: 2, ips: 4 },
      { term: 3, ips: 3 },
      { term: 4, ips: 4 },
    ]);
    expect(summary?.best.term).toBe(4);
    expect(summary?.lowest.term).toBe(1);
  });

  it("has nothing to compare in a first semester, and nothing without one", () => {
    expect(ipsSummary([{ term: 1, ips: 3.4 }])?.change).toBeNull();
    expect(ipsSummary([])).toBeNull();
  });
});
