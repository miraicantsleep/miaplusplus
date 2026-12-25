import {
  academicSample,
  ipsSample,
  type MiaProgress,
  type StudyTerm,
} from "../data";

export const ipkMaximum = 4;

/** Two decimals at most, without float noise. */
export const round2 = (value: number) => Math.round(value * 100) / 100;

/** The least SKS a curriculum carries at each degree level (Peraturan Rektor
 *  ITS 33/2025, Pasal 25). D3 is not set there, so it has no target. */
const minimumCredits: Record<string, number> = {
  S1: 144,
  D4: 144,
  S2: 36,
  S3: 42,
};

/** The SKS reference for a degree level, or null when it is unknown. */
export function creditTarget(degree: string | null): number | null {
  return (degree && minimumCredits[degree]) || null;
}

/** Whether SKEM counts toward graduation: Sarjana and Sarjana Terapan
 *  only (Pasal 1 and 71). Null when the level is unknown. */
export function skemRequiredFor(degree: string | null): boolean | null {
  if (degree === "S1" || degree === "D4") return true;
  if (degree === "S2" || degree === "S3") return false;
  return null;
}

export type IpsPoint = { term: number; ips: number };

/** IPK, earned SKS and IPS points from MIA, or the sample. */
export function academicRecord(
  demo: boolean,
  progress: MiaProgress | null,
  history: StudyTerm[] | undefined,
) {
  const rawSks = demo ? academicSample.earnedSks : progress?.sks_lulus;
  const earned =
    rawSks != null && Number.isFinite(rawSks) && rawSks >= 0 ? rawSks : null;
  const rawIpk = demo ? academicSample.ipk : progress?.ipk;
  // Before any course is graded, e.g. in a first semester, MIA reports an
  // IPK of 0 with no SKS passed: there is no IPK yet.
  const ungraded = rawIpk === 0 && earned === 0;
  const ipk =
    rawIpk != null && rawIpk >= 0 && rawIpk <= ipkMaximum && !ungraded
      ? rawIpk
      : null;
  const taken = demo ? 114 : (progress?.sks_tempuh ?? null);
  const grades = new Map<number, number>();
  if (demo) ipsSample.forEach((ips, index) => grades.set(index + 1, ips));
  else
    for (const { semester_tempuh: term, ips } of history ?? [])
      if (
        term != null &&
        Number.isInteger(term) &&
        term > 0 &&
        ips != null &&
        ips >= 0 &&
        ips <= ipkMaximum
      )
        grades.set(term, ips);
  const points: IpsPoint[] = [...grades]
    .sort(([a], [b]) => a - b)
    .map(([term, ips]) => ({ term, ips }));
  return { ipk, earned, taken, points };
}

/** How far a quantity is toward its target. It never reads 100% while
 *  something is still missing. */
export function progress(value: number, target: number) {
  const left = Math.max(0, round2(target - value));
  return {
    left,
    percent: Math.min(left ? 99 : 100, Math.round((value / target) * 100)),
  };
}

/** The difference between two grades. */
export function gradeChange(from: number, to: number): number {
  return round2(to - from);
}

/** "+0.20", "−0.11" or "0.00", with a true minus sign. */
export function signedGrade(value: number): string {
  return `${value > 0 ? "+" : value < 0 ? "−" : ""}${Math.abs(value).toFixed(2)}`;
}

/** The latest semester against the one before it, the best (most recent on
 *  a tie) and the lowest. */
export function ipsSummary(points: IpsPoint[]) {
  if (!points.length) return null;
  const latest = points[points.length - 1];
  const previous = points.length > 1 ? points[points.length - 2] : null;
  let best = points[0];
  let lowest = points[0];
  for (const point of points) {
    if (point.ips >= best.ips) best = point;
    if (point.ips < lowest.ips) lowest = point;
  }
  return {
    latest,
    previous,
    change: previous ? gradeChange(previous.ips, latest.ips) : null,
    best,
    lowest,
  };
}

/** SKS of the classes on this semester's timetable. */
export function currentSks(courses: { sks?: number | null }[] | null): number {
  return (courses ?? []).reduce(
    (sum, course) =>
      sum + (course.sks != null && course.sks > 0 ? course.sks : 0),
    0,
  );
}
