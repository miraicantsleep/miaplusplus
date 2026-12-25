import { describe, expect, it } from "vitest";
import {
  allowanceText,
  attendanceRisk,
  attendanceSummary,
  attendedShare,
  byRisk,
  semesterMeetings,
} from "./presensi";

const stats = (hadir: number, izin = 0, sakit = 0, alpa = 0) => ({
  hadir,
  izin,
  sakit,
  alpa,
});

describe("attendanceRisk", () => {
  it("allows 3 misses of 16 meetings at 80%", () => {
    const risk = attendanceRisk(stats(10), 80);
    expect(risk.required).toBe(13);
    expect(risk.allowance).toBe(3);
    expect(risk.state).toBe("safe");
    expect(risk.rate).toBe(100);
  });

  it("uses up the allowance with absences", () => {
    expect(attendanceRisk(stats(9, 0, 0, 2), 80).state).toBe("watch");
    expect(attendanceRisk(stats(9, 0, 0, 3), 80).state).toBe("risk");
    const over = attendanceRisk(stats(9, 0, 0, 4), 80);
    expect(over.state).toBe("over");
    expect(over.allowance).toBe(-1);
  });

  it("counts excused and sick as attended", () => {
    const risk = attendanceRisk(stats(8, 2, 1), 80);
    expect(risk.attended).toBe(11);
    expect(risk.allowance).toBe(3);
    expect(attendanceRisk(stats(8, 2, 1, 1), 80).allowance).toBe(2);
  });

  it("grows the plan when more meetings were recorded than planned", () => {
    const risk = attendanceRisk(stats(18), 80);
    expect(risk.required).toBe(15);
    expect(risk.allowance).toBe(3);
  });

  it("counts over every meeting MIA has opened, plan or not", () => {
    expect(semesterMeetings()).toBe(16);
    expect(semesterMeetings(0, 3)).toBe(16);
    expect(semesterMeetings(14, 3)).toBe(14);
    expect(semesterMeetings(undefined, 20)).toBe(20);
    const risk = attendanceRisk(stats(8, 0, 0, 2), 80, { planned: 20 });
    expect(risk).toMatchObject({ planned: 20, required: 16, allowance: 2 });
  });

  it("handles no recorded meetings", () => {
    const risk = attendanceRisk(
      { hadir: null, izin: null, sakit: null, alpa: null },
      80,
    );
    expect(risk.rate).toBeNull();
    expect(risk.allowance).toBe(3);
  });
});

describe("allowanceText and byRisk", () => {
  it("describes the allowance", () => {
    expect(allowanceText(attendanceRisk(stats(10), 80))).toBe(
      "3 absences left",
    );
    expect(allowanceText(attendanceRisk(stats(9, 0, 0, 2), 80))).toBe(
      "1 absence left",
    );
    expect(allowanceText(attendanceRisk(stats(9, 0, 0, 5), 80))).toBe(
      "2 absences over the limit",
    );
  });

  it("orders by smallest allowance first", () => {
    const items = [
      { id: "a", risk: attendanceRisk(stats(10), 80) },
      { id: "b", risk: attendanceRisk(stats(9, 0, 0, 3), 80) },
    ];
    expect(byRisk(items).map((item) => item.id)).toEqual(["b", "a"]);
  });
});

describe("attendanceSummary", () => {
  const safe = { risk: attendanceRisk(stats(10), 80) };
  const watch = { risk: attendanceRisk(stats(9, 0, 0, 2), 80) };
  const none = { risk: attendanceRisk(stats(9, 0, 0, 3), 80) };
  const over = { risk: attendanceRisk(stats(9, 0, 0, 5), 80) };

  it("says nothing before any course has totals", () => {
    expect(attendanceSummary([])).toBeNull();
  });
  it("gives the fewest absences left when every course is safe", () => {
    const tighter = { risk: attendanceRisk(stats(9, 0, 0, 1), 80) };
    expect(attendanceSummary([safe, tighter])).toBe(
      "At least 2 absences left in every course",
    );
  });
  it("does not speak for every course while some totals are missing", () => {
    expect(attendanceSummary([safe], "en", false)).toBeNull();
    expect(attendanceSummary([safe, watch], "en", false)).toBe(
      "1 course near the absence limit",
    );
  });
  it("counts courses with one absence or none left as near the limit", () => {
    expect(attendanceSummary([safe, watch, none])).toBe(
      "2 courses near the absence limit",
    );
  });
  it("puts courses that cannot reach the minimum first", () => {
    expect(attendanceSummary([over, safe])).toBe(
      "1 course over the absence limit",
    );
    expect(attendanceSummary([over, watch, none])).toBe(
      "1 course over the limit · 2 near it",
    );
  });
});

describe("attendedShare", () => {
  it("counts excused and sick as attended", () => {
    expect(attendedShare({ hadir: 10, izin: 1, sakit: 0, alpa: 0 })).toEqual({
      attended: 11,
      recorded: 11,
      rate: 100,
    });
    expect(attendedShare({ hadir: 8, izin: 0, sakit: 1, alpa: 2 }).rate).toBe(
      82,
    );
  });
  it("has no rate before anything is recorded", () => {
    expect(
      attendedShare({ hadir: null, izin: null, sakit: null, alpa: null }).rate,
    ).toBeNull();
  });
});
