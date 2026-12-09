<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { stillOpen } from "../assignments/status";
  import { addDays, eventTimestamp, type AgendaEvent } from "../data";
  import {
    courseOf,
    dayLabel,
    relativeTime,
  } from "$lib/workspace/display-format.svelte";

  /** The next deadlines, soonest first, with how long is left. */
  let {
    upcoming,
    today,
    now,
    onselect,
    limit = 6,
  }: {
    upcoming: AgendaEvent[];
    today: string;
    now: number;
    onselect: (event: AgendaEvent) => void;
    limit?: number;
  } = $props();

  const weekEnd = $derived(Date.parse(`${addDays(today, 7)}T00:00:00+07:00`));
  const soon = $derived(
    upcoming.filter((event) => eventTimestamp(event) < weekEnd).slice(0, limit),
  );
</script>

{#if soon.length}
  <ul class="due">
    {#each soon as event, index (event.id)}
      {@const left = eventTimestamp(event) - now}
      <li
        class="enter"
        class:done={event.submission === "submitted"}
        style:--i={index}
      >
        <button type="button" onclick={() => onselect(event)}>
          <CourseTag name={courseOf(event)} size="sm" />
          <span class="text">
            <span class="title">{event.title}</span>
            <span class="meta num">
              <span class:urgent={left < 86_400_000 && stillOpen(event)}
                >{dayLabel(event.date, today)}, {event.time}</span
              >
              <span class="left"
                >{event.submission === "submitted"
                  ? t("Submitted")
                  : `${event.submission === "draft" ? t("Draft · due") : t("Due")} ${relativeTime(eventTimestamp(event), now)}`}</span
              >
            </span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  /* Finished rows step back in ink, not opacity, so they keep AA contrast. */
  .done .title {
    color: var(--fg-muted);
    text-decoration: line-through;
    text-decoration-color: color-mix(in oklch, currentColor 60%, transparent);
  }
  .due {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2-5, 0.625rem);
    width: calc(100% + var(--row-inset) * 2);
    margin-inline: calc(var(--row-inset) * -1);
    padding: var(--space-2) var(--row-inset);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  button:hover {
    background: var(--hover);
  }
  button > :global(.tag) {
    margin-top: 0.1875rem;
  }
  .text {
    display: grid;
    flex: 1;
    min-width: 0;
    gap: 0.125rem;
  }
  .title {
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    font-size: var(--text-sm);
    font-weight: 500;
    line-height: 1.35;
  }
  .meta {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .urgent {
    color: var(--accent-ink);
    font-weight: 500;
  }
  .left {
    flex: none;
  }
</style>
