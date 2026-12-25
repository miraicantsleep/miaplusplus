import {
  eventTimestamp,
  type ActivityKind,
  type AgendaEvent,
  type Submission,
} from "../data";
import type { Message } from "../../i18n/messages";

export const activityLabels: Record<ActivityKind, Message> = {
  assign: "Assignment",
  quiz: "Quiz",
  forum: "Forum",
  lesson: "Lesson",
  workshop: "Workshop",
  other: "Activity",
};

/** Written out, because "Quiz" does not pluralise by adding an s. */
export const activityPlurals: Record<ActivityKind, Message> = {
  assign: "Assignments",
  quiz: "Quizzes",
  forum: "Forums",
  lesson: "Lessons",
  workshop: "Workshops",
  other: "Activities",
};

/** A deadline Classroom names no type for is a plain assignment. */
export function kindOf(event: AgendaEvent): ActivityKind {
  return event.activity ?? "assign";
}

export type StatusBadge = {
  label: Message;
  tone: "neutral" | "danger" | "warning" | "success";
};

/**
 * A badge for the student's own submission. Shown only when Classroom
 * reported it; an unknown status shows nothing rather than a guess.
 */
export function submissionBadge(
  submission: Submission | undefined,
  passed: boolean,
  activity?: AgendaEvent["activity"],
): StatusBadge | null {
  switch (submission) {
    case "submitted":
      // A quiz is "submitted" once Classroom shows a finished attempt.
      return {
        label: activity === "quiz" ? "Finished" : "Submitted",
        tone: "success",
      };
    case "draft":
      return { label: "Draft, not submitted", tone: "warning" };
    case "not_submitted":
      return { label: "Not submitted", tone: passed ? "danger" : "neutral" };
    case "nothing_to_submit":
      return { label: "Nothing to submit", tone: "neutral" };
    default:
      return null;
  }
}

/**
 * The badge a row in a list gets: only a status that stands out. "Not
 * submitted" would be on nearly every row that is still to come, so it says
 * nothing there; the event sheet gives every status.
 */
export function rowBadge(
  event: AgendaEvent,
  passed: boolean,
): StatusBadge | null {
  const badge = submissionBadge(event.submission, passed, event.activity);
  return badge?.tone === "neutral" ? null : badge;
}

/** Classroom shows the work handed in: a submitted assignment or a finished
 *  quiz attempt. Shown struck through, as done. */
export function isFinished(event: AgendaEvent): boolean {
  return event.kind === "deadline" && event.submission === "submitted";
}

/** Whether the student may still have something to do for this deadline. */
export function stillOpen(event: AgendaEvent): boolean {
  return (
    !event.settled &&
    event.submission !== "submitted" &&
    event.submission !== "nothing_to_submit"
  );
}

/** Due within 24 hours with something still to do: what the accent marks. */
export function dueSoon(event: AgendaEvent, now: number): boolean {
  if (event.dateless || !stillOpen(event)) return false;
  const left = eventTimestamp(event) - now;
  return left >= 0 && left < 86_400_000;
}
