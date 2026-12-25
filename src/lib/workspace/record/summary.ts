import { t } from "$lib/i18n/locale.svelte";
import { totalSks, type GradedCourse } from "./transcript";

/** "1 course" or "10 courses". */
export const courseCount = (count: number) =>
  t(count === 1 ? "{count} course" : "{count} courses", { count });

/** What a transcript holds: "10 courses" and "33 SKS graded". */
export const transcriptFacts = (courses: GradedCourse[]) => [
  courseCount(courses.length),
  t("{count} SKS graded", { count: totalSks(courses) }),
];

/** "37.5 credits to go", or that there are none. */
export const creditsToGo = (left: number) =>
  left ? t("{value1} credits to go", { value1: left }) : t("Target reached");
