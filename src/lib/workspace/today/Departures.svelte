<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import {
    isFinished,
    stillOpen,
    submissionBadge,
  } from "../assignments/status";
  import { eventTimestamp, type AgendaEvent } from "../data";
  import {
    courseOf,
    duration,
    endTimestamp,
    relativeTime,
    standing,
    type Standing,
  } from "$lib/workspace/display-format.svelte";

  /**
   * The day as a departures board: time, line, room, and where each item
   * stands right now. The next departure carries the signal colour.
   */
  let {
    events,
    now,
    next,
    label,
    onselect,
    dense = false,
    flush = false,
  }: {
    events: AgendaEvent[];
    now: number;
    /** The next item still to come, highlighted. */
    next?: AgendaEvent;
    label: string;
    onselect: (event: AgendaEvent) => void;
    dense?: boolean;
    /** Outward hover/highlight bleed so text aligns flush with section headings. */
    flush?: boolean;
  } = $props();

  /** Highlight only one focal row: while a class is on now, don't also tint "next". */
  const hasNow = $derived(
    events.some(
      (event) =>
        event.kind === "class" &&
        eventTimestamp(event) <= now &&
        endTimestamp(event) >= now,
    ),
  );
  const focalNext = $derived(hasNow ? undefined : next);

  function statusText(event: AgendaEvent, state: Standing) {
    const start = eventTimestamp(event);
    if (event.kind === "deadline")
      return state === "done"
        ? t(
            submissionBadge(event.submission, true, event.activity)?.label ??
              "Deadline passed",
          )
        : stillOpen(event)
          ? t("Due {value1}", { value1: relativeTime(start, now) })
          : t(
              submissionBadge(event.submission, false, event.activity)?.label ??
                "Nothing to submit",
            );
    if (state === "done") return t("Done");
    if (state === "now")
      return t("Ends {value1}", {
        value1: relativeTime(endTimestamp(event), now),
      });
    // Matches the side peek: "Starts in 18 h", like "Ends in" and "Due in".
    return t("Starts {value1}", { value1: relativeTime(start, now) });
  }

  function progress(event: AgendaEvent) {
    const start = eventTimestamp(event);
    const end = endTimestamp(event);
    return Math.min(1, Math.max(0, (now - start) / (end - start || 1)));
  }
</script>

<!-- Rendered in the status column, or, in a narrow board, on the line under
     the title; CSS shows exactly one, so it is read once. -->
{#snippet status(event: AgendaEvent, state: Standing, deadline: boolean)}
  {#if state === "now"}<span class="live pulse" aria-hidden="true"
    ></span>{:else if state === "done" && !deadline}<Icon
      name="check"
      size={12}
    />{/if}
  <span class="status-text">
    {#if state === "now"}<span class="sr-only"
        >{t("In progress.")}
      </span>{:else if state === "next"}<span class="next-label"
        >{t("Next")}</span
      >
    {/if}{statusText(event, state)}
  </span>
{/snippet}

<ol class="board" class:dense class:flush aria-label={label}>
  {#if !dense}
    <li class="columns" aria-hidden="true">
      <span>{t("Time")}</span><span>{t("Course")}</span><span>{t("Room")}</span
      ><span>{t("Status")}</span>
    </li>
  {/if}
  {#each events as event, index (event.id)}
    {@const state = standing(event, now, focalNext)}
    {@const deadline = event.kind === "deadline"}
    <li class="enter" style:--i={index}>
      <button
        type="button"
        class={["row", state]}
        class:deadline
        class:finished={isFinished(event)}
        onclick={() => onselect(event)}
      >
        <!-- A deadline's flag sits where a class shows its end, so every
             start time lines up down the column. -->
        <span class="time num">
          <span class="start">{event.time}</span>
          {#if deadline}<span class="end flag"
              ><Icon name="flag" size={12} weight="fill" /></span
            >{:else if event.endTime}<span class="end">{event.endTime}</span
            >{/if}
        </span>
        <span class="course">
          <CourseTag name={courseOf(event)} />
          <span class="names">
            <span class="title">{event.title}</span>
            <span class="sub" class:roomed={!deadline && event.location}
              ><span class="sub-text"
                >{deadline
                  ? event.course
                  : event.course && event.course !== event.title
                    ? event.course
                    : duration(event.time, event.endTime) || t("Class")}</span
              >{#if event.location}<span class="sub-room"
                  ><span class="plate small">{event.location}</span></span
                >{/if}<span class="sub-status"
                >{@render status(event, state, deadline)}</span
              ></span
            >
          </span>
        </span>
        {#if !dense}
          <span class="room">
            {#if event.location}<span class="plate">{event.location}</span>{/if}
          </span>
        {/if}
        <span class="status">{@render status(event, state, deadline)}</span>
        {#if state === "now" && !deadline}
          <span
            class="elapsed"
            style:transform={`scaleX(${progress(event)})`}
            aria-hidden="true"
          ></span>
        {/if}
      </button>
    </li>
  {/each}
</ol>

<style>
  .board {
    --cols: 4.5rem minmax(0, 1fr) 7.5rem 8.5rem;
    /* The board stacks by its own width, not the window's, so it also
       fits narrow places such as the login preview and the rail. */
    container: board / inline-size;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .dense {
    --cols: 3.25rem minmax(0, 1fr) auto;
  }
  .flush {
    margin-inline: calc(var(--row-inset) * -1);
    width: calc(100% + var(--row-inset) * 2);
  }
  .flush .row {
    border-radius: var(--radius-md);
  }
  /* A flush row's hairline keeps to the text's edges: drawn as the row's
     border it would bend round the row's rounded corners. */
  .flush li + li .row {
    border-top: 0;
  }
  .flush li + li .row::before {
    content: "";
    position: absolute;
    top: 0;
    inset-inline: var(--row-inset);
    border-top: 1px solid var(--line);
  }
  .flush li + li .next::before,
  .flush li + li .now::before,
  .flush li:has(.next, .now) + li .row::before {
    border-top-color: transparent;
  }
  /* Keep overlapping live classes cleanly joined with a rounded outer frame. */
  .flush li:has(.now) + li .now {
    border-top-left-radius: 0;
    border-top-right-radius: 0;
  }
  .flush li:has(.now):has(+ li .now) .now {
    border-bottom-left-radius: 0;
    border-bottom-right-radius: 0;
  }
  .columns {
    display: grid;
    grid-template-columns: var(--cols);
    gap: var(--space-3);
    padding: 0 var(--row-inset) var(--space-1-5);
    border-bottom: 1px solid var(--line);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .columns span:last-child {
    text-align: end;
  }
  li + li .row,
  .columns + li .row {
    border-top: 1px solid var(--line);
  }
  .columns + li .row {
    border-top: 0;
  }
  .row {
    position: relative;
    display: grid;
    grid-template-columns: var(--cols);
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: 3.5rem;
    padding: var(--space-2) var(--row-inset);
    border: 0;
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .dense .row {
    min-height: 2.75rem;
    padding-block: var(--space-1-5);
  }
  /* A room plate's frame sits on the bottom edge of its line, where text
     would leave air under its letters. The row gives that air back, so the
     hairline under a plate sits as far from it as from the title over it. */
  .dense .row:has(.sub-room) {
    padding-bottom: calc(var(--space-1-5) + var(--space-1));
  }
  .row:hover {
    background: var(--hover);
  }
  .row:focus-visible {
    z-index: 1;
    outline-offset: -2px;
    border-radius: var(--radius-sm);
  }
  .time {
    display: grid;
    gap: 0.125rem;
  }
  .start {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-md);
    font-weight: 600;
    letter-spacing: -0.01em;
    line-height: 1.1;
  }
  .dense .start {
    font-size: var(--text-sm);
  }
  .flag {
    display: flex;
    align-items: center;
    min-height: calc(var(--text-xs) * 1.5);
  }
  .end {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .course {
    display: flex;
    align-items: center;
    gap: var(--space-2-5, 0.625rem);
    min-width: 0;
  }
  .names {
    display: grid;
    min-width: 0;
  }
  .title,
  .sub-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .title {
    font-size: var(--text-base);
    font-weight: 500;
  }
  .dense .title {
    font-size: var(--text-sm);
  }
  .sub {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    min-width: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .plate {
    display: inline-flex;
    align-items: center;
    max-width: 100%;
    min-height: 1.25rem;
    overflow: hidden;
    padding: 0.125rem 0.375rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    font: 500 var(--text-xs) / 1.2 var(--font-mono);
    text-overflow: ellipsis;
    white-space: nowrap;
    vertical-align: middle;
  }
  /* The room is half of "where next": a long plate wraps onto a second
     line instead of losing its number to an ellipsis. */
  .room .plate {
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .sub-room {
    flex: none;
  }
  /* The status's second home, used only by a narrow board. */
  .sub-status {
    display: none;
  }
  .board:not(.dense) .sub-room {
    display: none;
  }
  .plate.small {
    min-height: 1.125rem;
    height: 1.125rem;
    padding: 0 0.3125rem;
    font-size: var(--text-2xs);
    line-height: 1;
  }
  .status {
    display: inline-flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-1-5);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    text-align: end;
    white-space: nowrap;
  }
  .dense .status {
    font-size: var(--text-xs);
  }
  .next-label {
    margin-inline-end: var(--space-1-5);
    padding: 0.125rem 0.3125rem;
    border-radius: var(--radius-xs);
    background: var(--accent);
    color: var(--accent-on);
    font-size: var(--text-2xs);
    font-weight: 600;
  }
  .next .status,
  .now .status {
    color: var(--accent-ink);
    font-weight: 500;
  }
  .next {
    background: var(--accent-soft);
  }
  .next:hover {
    background: color-mix(in oklch, var(--accent-soft) 80%, var(--hover));
  }
  .now {
    background: var(--accent-soft);
  }
  .live {
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in oklch, var(--accent) 22%, transparent);
  }
  .elapsed {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    background: var(--accent);
    transform-origin: left;
    transition: transform 600ms var(--ease-out);
  }
  /* Finished rows step back in ink, not opacity, so they keep AA contrast. */
  .done .time,
  .done .title,
  .done .plate {
    color: var(--fg-muted);
  }
  .done .status {
    color: var(--fg-muted);
  }
  @container board (max-width: 34rem) {
    .columns,
    .row {
      --cols: 3.5rem minmax(0, 1fr);
    }
    .columns,
    .room {
      display: none;
    }
    /* The room comes last on its line, after when: a row's bottom edge
       then always meets the plate, whose frame the padding below allows
       for, even when a long room wraps onto a line of its own. */
    .board:not(.dense) .sub-room,
    .dense .sub-room {
      display: inline-flex;
      align-items: center;
      order: 1;
    }
    /* The times and the course tag centre on the row, as in the wide
       board, rather than hanging from the title's line. */
    .row {
      padding-block: var(--space-2-5, 0.625rem);
    }
    .board:not(.dense) .row:has(.sub-room) {
      padding-bottom: calc(var(--space-2-5, 0.625rem) + var(--space-1));
    }
    /* Two lines a row: the title, then where (or which course) and when.
       The tag already names the course, so a class with a room drops its
       second name. */
    .status,
    .sub.roomed .sub-text {
      display: none;
    }
    /* The line under the title is a run of facts: it wraps rather than
       run off the screen, and a fact that starts a line drops its dot. */
    .sub {
      --fact-sep: 0.875rem;
      flex-wrap: wrap;
      gap: 0.125rem var(--fact-sep);
      margin-top: 0.125rem;
      overflow-x: clip;
    }
    .sub > * {
      margin-inline-start: calc(var(--fact-sep) * -1);
      padding-inline-start: var(--fact-sep);
    }
    /* A course name gives way to the status before the status wraps. */
    .sub-text {
      flex: 1 1 0;
      min-width: 4.5rem;
      max-width: max-content;
    }
    .sub-status {
      display: inline-flex;
      flex: none;
      align-items: center;
      gap: var(--space-1);
      white-space: nowrap;
    }
    .sub-status::before,
    .sub-room::before {
      content: "·";
      content: "·" / "";
      display: inline-block;
      width: var(--fact-sep);
      margin-inline-start: calc(var(--fact-sep) * -1);
      color: var(--fg-faint);
      text-align: center;
    }
    .sub-status::before {
      margin-inline-end: calc(var(--space-1) * -1);
    }
    /* The tint already marks the next row; its label stays for screen
       readers. */
    .sub-status .next-label {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .next .sub-status,
    .now .sub-status {
      color: var(--accent-ink);
      font-weight: 500;
    }
  }
  @media (forced-colors: active) {
    .next,
    .now {
      outline: 2px solid Highlight;
      outline-offset: -2px;
    }
  }
  /* Handed in: struck through, like a ticked-off list. */
  .finished .title {
    text-decoration: line-through;
    text-decoration-color: color-mix(in oklch, currentColor 60%, transparent);
    color: var(--fg-muted);
  }
</style>
