import type { AttendanceStats } from "../data";
import { translate, type Language } from "../../i18n/messages";

/** The attendance minimum, as a share of planned meetings. */
export const attendanceMinimum = 80;

/** Meetings in a regular ITS semester, used when MIA gives no plan. */
const usualMeetings = 16;

/** How many meetings a course is counted over: what its lecturers plan, and
 *  never fewer than have been opened. */
export function semesterMeetings(plan?: number, opened = 0): number {
  return Math.max(plan || usualMeetings, opened);
}

export type RiskState = "safe" | "watch" | "risk" | "over";

/**
 * Meetings attended (present, excused or sick) and recorded, and the
 * attended share 0–100, or null before any meeting is recorded. The one
 * attendance figure every Presensi surface shows.
 */
export function attendedShare(stats: AttendanceStats): {
  attended: number;
  recorded: number;
  rate: number | null;
} {
  const attended = (stats.hadir ?? 0) + (stats.izin ?? 0) + (stats.sakit ?? 0);
  const recorded = attended + (stats.alpa ?? 0);
  return {
    attended,
    recorded,
    rate: recorded ? Math.round((attended / recorded) * 100) : null,
  };
}

export type AttendanceRisk = {
  /** Meetings recorded so far. */
  recorded: number;
  /** Meetings that count toward the minimum. */
  attended: number;
  /** Attended share of recorded meetings, 0–100, or null with none. */
  rate: number | null;
  /** Meetings the semester has in all. */
  planned: number;
  /** Meetings the student must attend over the whole semester. */
  required: number;
  /** Further meetings the student can miss and still reach the minimum. */
  allowance: number;
  state: RiskState;
};

/**
 * How close a course is to its attendance minimum. The minimum applies to
 * the planned meetings for the semester, so absences already recorded use up
 * an allowance of `planned − required` missed meetings. Excused and sick
 * meetings count as attended; only absences use up the allowance.
 */
export function attendanceRisk(
  stats: AttendanceStats,
  minimum: number = attendanceMinimum,
  options: { planned?: number } = {},
): AttendanceRisk {
  // Excused and sick meetings count as attended.
  const { attended, recorded, rate } = attendedShare(stats);
  const planned = semesterMeetings(options.planned, recorded);
  const required = Math.ceil(
    (planned * Math.min(100, Math.max(0, minimum))) / 100,
  );
  const missed = recorded - attended;
  const allowance = planned - required - missed;
  const state: RiskState =
    allowance < 0
      ? "over"
      : allowance === 0
        ? "risk"
        : allowance <= 1
          ? "watch"
          : "safe";
  return {
    recorded,
    attended,
    rate,
    planned,
    required,
    allowance,
    state,
  };
}

/** "2 absences left", "1 absence left", "No absences left" or
 *  "1 absence over the limit" once the minimum is out of reach. */
export function allowanceText(
  risk: AttendanceRisk,
  language: Language = "en",
): string {
  if (risk.allowance > 0)
    return translate(
      language,
      risk.allowance === 1 ? "{count} absence left" : "{count} absences left",
      { count: risk.allowance },
    );
  if (risk.allowance === 0) return translate(language, "No absences left");
  const count = -risk.allowance;
  return translate(
    language,
    count === 1
      ? "{count} absence over the limit"
      : "{count} absences over the limit",
    { count },
  );
}

/**
 * Every course's standing in one line: how many can no longer reach the
 * minimum, how many have one absence or none left, or else the fewest
 * absences any of them still allows. The minimum is a share of planned
 * meetings, so this speaks in absences left, never a bare percentage.
 * Null before any course has totals, and when the rest are fine but some are
 * missing: a course without totals may be the one with nothing left.
 */
export function attendanceSummary(
  items: { risk: AttendanceRisk }[],
  language: Language = "en",
  complete = true,
): string | null {
  if (!items.length) return null;
  const courses = (count: number) =>
    `${count} ${translate(language, count === 1 ? "course" : "courses")}`;
  const below = items.filter(({ risk }) => risk.state === "over").length;
  const close = items.filter(
    ({ risk }) => risk.state === "watch" || risk.state === "risk",
  ).length;
  if (below && close)
    return translate(language, "{below} over the limit · {close} near it", {
      below: courses(below),
      close,
    });
  if (below)
    return translate(language, "{below} over the absence limit", {
      below: courses(below),
    });
  if (close)
    return translate(language, "{close} near the absence limit", {
      close: courses(close),
    });
  if (!complete) return null;
  return translate(language, "At least {count} absences left in every course", {
    count: Math.min(...items.map(({ risk }) => risk.allowance)),
  });
}

/** Courses ordered from the smallest allowance, for "closest to the limit". */
export function byRisk<T extends { risk: AttendanceRisk }>(items: T[]): T[] {
  return [...items].sort(
    (a, b) =>
      a.risk.allowance - b.risk.allowance ||
      (a.risk.rate ?? 100) - (b.risk.rate ?? 100),
  );
}
