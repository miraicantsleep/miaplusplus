import { addDays, type AgendaEvent } from "../data";
import type { Message } from "../../i18n/messages";

export type DeadlineTab = "upcoming" | "past" | "all";

export type DeadlineGroup = {
  id: "today" | "tomorrow" | "week" | "later" | "dateless" | "past";
  title: Message;
  items: AgendaEvent[];
};

/**
 * Deadlines by how soon they are due, then the work without a date and what
 * has passed. "In the next 7 days" ends where the count beside Assignments
 * does. Each list keeps the order it comes in.
 */
export function deadlineGroups(
  upcoming: AgendaEvent[],
  dateless: AgendaEvent[],
  past: AgendaEvent[],
  today: string,
): DeadlineGroup[] {
  const tomorrow = addDays(today, 1);
  const weekEnd = addDays(today, 7);
  const due = (on: (date: string) => boolean) =>
    upcoming.filter((event) => on(event.date));
  return [
    {
      id: "today",
      title: "Later today",
      items: due((date) => date === today),
    },
    {
      id: "tomorrow",
      title: "Tomorrow",
      items: due((date) => date === tomorrow),
    },
    {
      id: "week",
      title: "In the next 7 days",
      items: due((date) => date > tomorrow && date < weekEnd),
    },
    { id: "later", title: "Later", items: due((date) => date >= weekEnd) },
    { id: "dateless", title: "No due date", items: dateless },
    { id: "past", title: "Passed", items: past },
  ];
}

/** The groups a tab opens, down to the deadlines that fit; a group with none
 *  left goes. */
export function groupsInTab(
  groups: DeadlineGroup[],
  tab: DeadlineTab,
  fits: (event: AgendaEvent) => boolean,
): DeadlineGroup[] {
  return groups
    .filter(({ id }) => tab === "all" || (tab === "past") === (id === "past"))
    .map((group) => ({ ...group, items: group.items.filter(fits) }))
    .filter((group) => group.items.length);
}

export function countIn(groups: DeadlineGroup[]): number {
  return groups.reduce((sum, group) => sum + group.items.length, 0);
}
