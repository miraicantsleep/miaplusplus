import { t } from "$lib/i18n/locale.svelte";
import { daysBetween } from "../data";
import type { ExamItem } from "./exams";

/** "UTS", "UAS", "Exam" or "Special session". */
export function examKind(kind: ExamItem["kind"]): string {
  if (kind === "UTS" || kind === "UAS") return kind;
  return kind === "Exam" ? t("Exam") : t("Special session");
}

/** "Today", "Tomorrow" or "In 5 days". */
export function examCountdown(date: string, today: string): string {
  const days = daysBetween(today, date);
  if (days <= 0) return t("Today");
  if (days === 1) return t("Tomorrow");
  return t("In {count} days", { count: days });
}
