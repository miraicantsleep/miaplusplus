import type {
  Announcement,
  ClassroomAnnouncements,
  ClassroomFinished,
  ClassroomSubmissions,
  Submission,
} from "../data";
import type { ClassroomMaterials } from "../materials/materials";
import { materialIds } from "../notify/notify";

/*
 * What to show when Classroom answers over data already on screen. A whole
 * answer stands as it is. An incomplete one wins where it says something, and
 * what it leaves out stays: an entry is missing because its page could not be
 * read far more often than because it is gone, and the next whole answer
 * settles which. `complete` stays false, so nothing takes it for a whole one.
 */

/** The entries, each with its older status where Classroom gave none. */
function keepStatuses<T extends { id: number; submission: Submission }>(
  entries: T[],
  older: T[],
): T[] {
  const before = new Map(older.map((item) => [item.id, item.submission]));
  return entries.map((entry) =>
    entry.submission === "unknown"
      ? { ...entry, submission: before.get(entry.id) ?? "unknown" }
      : entry,
  );
}

/** The entries, then the older ones that are not among them. */
function addMissing<T extends { id: number }>(entries: T[], older: T[]): T[] {
  const ids = new Set(entries.map((entry) => entry.id));
  return [...entries, ...older.filter((item) => !ids.has(item.id))];
}

/**
 * Undated work also leaves the answer once it is handed in, and an incomplete
 * one does not say which of the two it was. It stays until a whole answer:
 * work listed for too long does less harm than work that went missing.
 */
export function mergeSubmissions(
  data: ClassroomSubmissions,
  older: ClassroomSubmissions,
): ClassroomSubmissions {
  if (data.complete) return data;
  return {
    ...data,
    statuses: addMissing(
      keepStatuses(data.statuses, older.statuses),
      older.statuses,
    ),
    undated: addMissing(
      keepStatuses(data.undated, older.undated),
      older.undated,
    ),
  };
}

export function mergeFinished(
  data: ClassroomFinished,
  older: ClassroomFinished,
): ClassroomFinished {
  if (data.complete && !data.olderPending) return data;
  // The first of two passes lists all the work, but reads the status of the
  // older part only in the second. Until then the statuses shown stay.
  const finished = keepStatuses(data.finished, older.finished);
  return {
    ...data,
    finished: data.complete ? finished : addMissing(finished, older.finished),
  };
}

/** Newest first and undated last, the order Classroom's answer comes in. */
function newestFirst(a: Announcement, b: Announcement): number {
  const [first, second] = [a.postedAt ?? "", b.postedAt ?? ""];
  if (first === second) return b.id - a.id;
  return first < second ? 1 : -1;
}

export function mergeAnnouncements(
  data: ClassroomAnnouncements,
  older: ClassroomAnnouncements,
): ClassroomAnnouncements {
  if (data.complete) return data;
  return {
    ...data,
    posts: addMissing(data.posts, older.posts).sort(newestFirst),
  };
}

/**
 * Materials are not merged, because alerts for new ones compare whole lists.
 * An incomplete answer lacks every material of the courses it could not read,
 * so it takes the older list's place only when it has one that list does not.
 * That way a new material is never hidden, and nothing goes missing for no
 * gain.
 */
export function newerMaterials(
  data: ClassroomMaterials,
  older: ClassroomMaterials,
): ClassroomMaterials {
  if (data.complete) return data;
  const shown = new Set(materialIds(older));
  return materialIds(data).some((id) => !shown.has(id)) ? data : older;
}
