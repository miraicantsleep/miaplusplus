import { courseKey } from "./key";
import { courseHues } from "./palette";

const sortedKeys = (names: Iterable<string>) =>
  [...new Set([...names].map((name) => courseKey(name) || name))]
    .filter(Boolean)
    .sort();

/**
 * The hue slot of every course, in name order. The timetable's courses come
 * first, so a name that only Classroom or Presensi uses takes a slot after
 * them and never moves a class to another colour.
 */
export function courseSlots(
  timetable: Iterable<string>,
  others: Iterable<string> = [],
): Record<string, number> {
  const first = sortedKeys(timetable);
  const known = new Set(first);
  const rest = sortedKeys(others).filter((key) => !known.has(key));
  return Object.fromEntries(
    [...first, ...rest].map((key, index) => [key, index % courseHues.length]),
  );
}
