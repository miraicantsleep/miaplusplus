import { skemSample, type SkemProgress, type SkemSemester } from "../data";
import { progress } from "./record";

/** SKEM from Kemahasiswaan, or the sample, and whether it is still on its
 *  way. */
export function skemSource(ws: {
  demo: boolean;
  skem: { data: SkemProgress | null; error: string };
  skemState?: string;
}) {
  const data = ws.demo ? skemSample : ws.skem.data;
  return {
    data,
    loading: !data && !ws.skem.error && ws.skemState !== "failed",
  };
}

/** How far the credits are toward the target, when Kemahasiswaan gives both. */
export function creditProgress(skem: SkemProgress | null) {
  return skem?.credits != null && skem.target
    ? progress(skem.credits, skem.target)
    : null;
}

/** A semester the student has not reached yet, so nothing is late there. */
export function upcoming(item: SkemSemester, current?: number | null): boolean {
  return (
    item.status === "not_started" && current != null && item.semester > current
  );
}

/** Whether a semester's application still has to be made or sent. */
function toSubmit(item: SkemSemester, current?: number | null): boolean {
  return (
    (item.status === "not_started" || item.status === "not_submitted") &&
    !upcoming(item, current)
  );
}

/** How many semesters' applications still have to be made or sent. */
export function pendingApplications(skem: SkemProgress): number {
  return (skem.semesters ?? []).filter((item) =>
    toSubmit(item, skem.currentSemester),
  ).length;
}

/** What a semester's application needs from the student: `warning` when it is
 *  still to be sent, `danger` when it came back, nothing otherwise. */
export function applicationNeed(
  item: SkemSemester,
  current?: number | null,
): "warning" | "danger" | null {
  if (toSubmit(item, current)) return "warning";
  return item.status === "returned" || item.status === "incomplete"
    ? "danger"
    : null;
}
