<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { eventTimestamp, type AgendaEvent } from "../data";
  import { courseOf, dayLabel, relativeTime } from "../display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import {
    activityLabels,
    dueSoon,
    isFinished,
    kindOf,
    stillOpen,
    submissionBadge,
  } from "./status";

  /**
   * Deadlines, a row each: what is due, for which course, when, how long is
   * left and whether it is handed in. Pressing a row opens the event sheet,
   * which holds the rest.
   */
  let {
    items,
    passed = false,
    start = 0,
  }: {
    items: AgendaEvent[];
    passed?: boolean;
    /** Where these come in while the list arrives, group after group. */
    start?: number;
  } = $props();
  const ws = getWorkspace();
</script>

<ul>
  {#each items as event, index (event.id)}
    {@const kind = kindOf(event)}
    {@const badge = submissionBadge(event.submission, passed, event.activity)}
    <li class="enter" style:--i={start + index}>
      <button
        type="button"
        class="row"
        class:quiet={passed || !stillOpen(event)}
        onclick={() => ws.openEvent(event)}
      >
        <span class="row-lead"><CourseTag name={courseOf(event)} /></span>
        <span class="row-main">
          <span class={["row-title", { struck: isFinished(event) }]}
            >{event.title}</span
          >
          <span class="line">
            <span class="about facts">
              {#if !event.dateless}
                <time
                  class="day fact-plain num"
                  datetime="{event.date}T{event.time}+07:00"
                  >{dayLabel(event.date, ws.today)}, {event.time}</time
                >
              {/if}
              <span class="row-sub facts fact-plain">
                {#if event.course}
                  <span class:wide-only={!event.dateless}>{event.course}</span>
                {/if}
                {#if kind !== "assign"}
                  <span>{t(activityLabels[kind])}</span>
                {/if}
                {#if event.undated && !event.dateless}
                  <span class="note">{t("End of week (no date)")}</span>
                {/if}
              </span>
            </span>
            {#if !event.dateless}
              <span class={["left num", { soon: dueSoon(event, ws.now) }]}
                >{relativeTime(eventTimestamp(event), ws.now)}</span
              >
            {/if}
            {#if badge}
              <span class={["state", badge.tone]}
                ><Badge size="sm" tone={badge.tone}>{t(badge.label)}</Badge
                ></span
              >
            {/if}
          </span>
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .day {
    color: var(--fg);
  }
  .left {
    color: var(--fg-muted);
  }
  .soon {
    color: var(--accent-ink);
    font-weight: 500;
  }
  /* Passed, or with nothing left to do. */
  .quiet :is(.row-title, .day) {
    color: var(--fg-muted);
  }

  /* Folded, the name stands over when it is due and what kind of work it is,
     with how long is left at the end of the line, where it reads down the
     list. The tag says which course it is, and its name is still read out. */
  .line {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-1) var(--space-3);
    font-size: var(--text-sm);
    line-height: 1.4;
  }
  .about {
    row-gap: var(--space-0-5);
  }
  .row-sub {
    display: contents;
  }
  .note {
    text-wrap: balance;
  }
  .state {
    display: grid;
    grid-column: 1 / -1;
    justify-items: start;
  }
  /* Without a column for it, a status is given only where it stands out. */
  @container rows (max-width: 55.99rem) {
    .neutral {
      display: none;
    }
  }

  /* With room, the date has a column of its own, with how long is left right
     under it however many lines the name takes. */
  @container rows (min-width: 42rem) {
    .row-main {
      grid-template:
        "title day" auto
        "title left" 1fr
        "sub left" auto / minmax(0, 1fr) 10rem;
      gap: 0 var(--space-4);
      align-items: start;
    }
    .line,
    .about {
      display: contents;
    }
    .row-title {
      grid-area: title;
    }
    .row-sub {
      display: flex;
      grid-area: sub;
      margin-top: var(--space-0-5);
    }
    .day {
      grid-area: day;
      font-size: var(--text-base);
      text-align: end;
    }
    .left {
      grid-area: left;
      margin-top: var(--space-0-5);
      text-align: end;
    }
    .state {
      grid-column: 1;
      margin-top: var(--space-1);
    }
  }
  /* With more, so has the status. */
  @container rows (min-width: 56rem) {
    .row-main {
      grid-template:
        "title state day" auto
        "title state left" 1fr
        "sub state left" auto / minmax(0, 1fr) var(--state-column) 10rem;
    }
    .state {
      grid-area: state;
      align-items: center;
      height: var(--row-text);
      margin: 0;
    }
  }
</style>
