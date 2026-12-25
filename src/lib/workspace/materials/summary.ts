import { locale, t } from "$lib/i18n/locale.svelte";
import { changedLabel } from "./materials";

/** "8 items · updated today": how many there are and when the last changed. */
export function itemSummary(
  count: number,
  changed: number | null,
  today: string,
): string {
  if (changed === null)
    return t(count === 1 ? "{count} item" : "{count} items", { count });
  const label = changedLabel(changed, today, locale.language);
  return t(
    count === 1
      ? "{count} item · updated {date}"
      : "{count} items · updated {date}",
    // "Today" in the middle of a line, but still "18 Oct".
    { count, date: /^\d/.test(label) ? label : label.toLocaleLowerCase() },
  );
}
