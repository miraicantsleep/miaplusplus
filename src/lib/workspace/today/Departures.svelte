<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { isFinished, rowBadge, submissionBadge } from "../assignments/status";
  import { eventTimestamp, type AgendaEvent } from "../data";
  import {
    courseOf,
    duration,
    endTimestamp,
    relativeTime,
    standing,
    type Standing,
  } from "$lib/workspace/display-format.svelte";
  import BoardRow from "./BoardRow.svelte";

  /**
   * A day as a departures board: every item says how long there is to go.
   * The day in front of the student also has names over its columns.
   */
  let {
    events,
    now,
    next,
    label,
    bare = false,
    flat = false,
    headed = false,
    onselect,
  }: {
    events: AgendaEvent[];
    now: number;
    /** The next item still to come, highlighted. */
    next?: AgendaEvent;
    label: string;
    /** Inside a frame that is already there, as in the agenda. */
    bare?: boolean;
    /** Straight on the page, without a frame. */
    flat?: boolean;
    headed?: boolean;
    onselect: (event: AgendaEvent) => void;
  } = $props();

  /** Which course work is for; of a class its code, or how long it takes. */
  function about(event: AgendaEvent) {
    if (event.kind === "class")
      return event.courseCode || duration(event.time, event.endTime);
    return event.course === event.title ? "" : event.course;
  }

  /** How long there is to go, in words; nothing once a badge says more. */
  function clock(event: AgendaEvent, at: Standing) {
    const start = eventTimestamp(event);
    if (event.kind === "deadline") {
      if (at !== "done" && !isFinished(event))
        return t("Due {value1}", { value1: relativeTime(start, now) });
      return rowBadge(event, at === "done")
        ? ""
        : t(
            submissionBadge(event.submission, true, event.activity)?.label ??
              "Deadline passed",
          );
    }
    if (at === "done") return t("Done");
    if (at === "now")
      return t("Ends {value1}", {
        value1: relativeTime(endTimestamp(event), now),
      });
    return t("Starts {value1}", { value1: relativeTime(start, now) });
  }

  function elapsed(event: AgendaEvent) {
    const start = eventTimestamp(event);
    const length = endTimestamp(event) - start || 1;
    return Math.min(1, Math.max(0, (now - start) / length));
  }
</script>

<ol class={bare ? undefined : ["rows", { flat }]} aria-label={label}>
  {#if headed}
    <li class="columns" aria-hidden="true">
      <span>{t("Time")}</span>
      <span>{t("Course")}</span>
      <span>{t("Room")}</span>
      <span>{t("Status")}</span>
    </li>
  {/if}
  {#each events as event, index (event.id)}
    {@const at = standing(event, now, next)}
    {@const deadline = event.kind === "deadline"}
    {@const badge = deadline ? rowBadge(event, at === "done") : null}
    {@const words = clock(event, at)}
    {@const current = at === "now" || at === "next"}
    <li class="enter" style:--i={index}>
      {#snippet sub()}
        {#if about(event)}
          <span class="row-sub wide-only">{about(event)}</span>
        {/if}
      {/snippet}
      <!-- A tinted row with the time left is plainly the one that is on or
           next, so a narrow board only reads its label out. -->
      {#snippet state()}
        {#if badge && !current}
          <Badge size="sm" tone={badge.tone}>{t(badge.label)}</Badge>
        {/if}
        {#if words}
          <span class={["words", { current }]}>
            {#if at === "next"}
              <span class="chip wide-only">{t("Next")}</span>
            {:else if at === "now"}
              <span class="live pulse" aria-hidden="true"></span>
              <span class="sr-only">{t("On now")}.</span>
            {:else if at === "done" && !deadline}
              <Icon name="check" size={14} />
            {/if}{words}
          </span>
        {/if}
      {/snippet}
      <BoardRow
        start={event.time}
        end={event.endTime}
        flag={deadline}
        course={courseOf(event)}
        title={event.title}
        room={event.location}
        standing={at}
        struck={isFinished(event)}
        elapsed={at === "now" ? elapsed(event) : undefined}
        {sub}
        state={current || badge || words ? state : undefined}
        onclick={() => onselect(event)}
      />
    </li>
  {/each}
</ol>

<style>
  /* Where there is room for a long time left, it stays on one line. */
  .flat {
    --state-column: clamp(9rem, 100cqi - 35rem, 12rem);
  }
  .columns {
    display: grid;
    grid-template-columns:
      calc(var(--keyline) - var(--space-3)) minmax(0, 1fr)
      var(--room-column) var(--state-column);
    gap: var(--space-3);
    padding: var(--space-2-5) var(--inset);
    background: var(--surface-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .columns :last-child {
    text-align: end;
  }
  .flat .columns {
    padding-block: 0 var(--space-2);
    background: none;
  }
  /* A lit row's own edge parts it from the ones around it. */
  .flat > li:has(> :global(:is(.now, .next)))::before,
  .flat > li:has(> :global(:is(.now, .next))) + li::before {
    background: none;
  }
  @container rows (max-width: 41.99rem) {
    .columns {
      display: none;
    }
  }
  .words {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    line-height: 1.3;
    text-wrap: balance;
  }
  /* The end of a wide row; folded, the start of a line. */
  @container rows (min-width: 42rem) {
    .words {
      text-align: end;
    }
  }
  .words.current {
    color: var(--accent-ink);
    font-weight: 500;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    height: 1.125rem;
    padding-inline: 0.3125rem;
    border-radius: var(--radius-xs);
    background: var(--accent);
    color: var(--accent-on);
    font-size: var(--text-2xs);
    font-weight: 600;
    line-height: 1;
    white-space: nowrap;
  }
  .live {
    width: 0.4375rem;
    height: 0.4375rem;
    flex: none;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in oklab, var(--accent) 22%, transparent);
  }
  @media (forced-colors: active) {
    .chip {
      forced-color-adjust: none;
    }
  }
</style>
