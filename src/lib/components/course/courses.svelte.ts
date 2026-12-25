import { untrack } from "svelte";
import { courseKey } from "./key";
import { courseChroma, courseHues } from "./palette";
import { courseSlots } from "./slots";

/**
 * Course lines: every course gets a stable hue and a short code, used on
 * every surface the course appears (calendar bars, deadlines, attendance),
 * the way a transit line keeps one colour and one bullet across a network.
 */

const stopwords = new Set([
  "dan",
  "di",
  "ke",
  "dari",
  "untuk",
  "yang",
  "dengan",
  "pada",
  "the",
  "of",
  "and",
  "for",
  "in",
  "to",
  "&",
]);

function hash(text: string) {
  let value = 2166136261;
  for (const char of text) {
    value ^= char.codePointAt(0)!;
    value = Math.imul(value, 16777619);
  }
  return value >>> 0;
}

export type CourseLine = { hue: number; chroma: number; code: string };

/**
 * Hue slots handed out to the courses on screen (see slots.ts), so up to
 * twelve courses never share a colour. Unregistered names fall back to a hash.
 */
const slots = $state<Record<string, number>>({});

/** The timetable's courses first, then the names other services use. */
export function registerCourses(
  names: Iterable<string>,
  others?: Iterable<string>,
) {
  const next = courseSlots(names, others);
  // Untracked: a calling effect depends on the names, never on the slots.
  untrack(() => {
    for (const key of Object.keys(slots)) if (!(key in next)) delete slots[key];
    for (const [key, slot] of Object.entries(next))
      if (slots[key] !== slot) slots[key] = slot;
  });
}

/** Stable line for a course name: same name, same colour and code. */
export function courseLine(name: string): CourseLine {
  const key = courseKey(name) || name;
  const index = slots[key] ?? hash(key) % courseHues.length;
  return {
    hue: courseHues[index],
    chroma: courseChroma[index],
    code: abbreviate(name),
  };
}

/** "Rekayasa Perangkat Lunak" → "RPL"; "Kewarganegaraan" → "KEW". */
export function abbreviate(name: string): string {
  const words = courseKey(name)
    .split(" ")
    .filter((word) => word && !stopwords.has(word));
  if (!words.length) return name.slice(0, 3).toUpperCase();
  if (words.length === 1) return words[0].slice(0, 3).toUpperCase();
  return words
    .map((word) =>
      /^\d+$/.test(word) || /^(i|ii|iii|iv|v|vi)$/.test(word)
        ? word.toUpperCase()
        : word[0].toUpperCase(),
    )
    .join("")
    .slice(0, 4);
}

/** Everything a course is found by: the name its tag comes from, the code on
 *  that tag, and what else it is called. */
export function courseText(
  name: string,
  ...others: (string | null | undefined)[]
): string {
  return [...new Set([name, abbreviate(name), ...others])]
    .filter(Boolean)
    .join(" ");
}

/** Inline style that gives an element its course line (use with .course-tone). */
export function lineStyle(name: string): string {
  const line = courseLine(name);
  return `--h: ${line.hue}; --cc: ${line.chroma}`;
}
