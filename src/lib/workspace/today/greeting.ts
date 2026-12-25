import { translate, type Language } from "../../i18n/messages";
import { formatJakartaTime } from "../data";

/**
 * "Good morning, Sari", by the first name and the hour in Surabaya. English
 * parts the day in three and Indonesian in four: pagi, siang, sore, malam.
 * Nothing without a name.
 */
export function greeting(
  name: string | null | undefined,
  now: number,
  language: Language,
): string {
  const first = name?.trim().split(/\s+/)[0];
  if (!first) return "";
  const hour = Number(formatJakartaTime(new Date(now)).slice(0, 2));
  const part =
    hour < 4 || hour >= 18
      ? "evening"
      : hour < (language === "id" ? 11 : 12)
        ? "morning"
        : language === "id" && hour >= 15
          ? "late afternoon"
          : "afternoon";
  return translate(language, "Good {part}, {first}", {
    part: translate(language, part),
    first,
  });
}
