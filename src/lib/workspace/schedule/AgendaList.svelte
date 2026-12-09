<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Departures from "../today/Departures.svelte";
  import { eventTimestamp, type AgendaEvent } from "../data";
  import {
    dayLabel,
    endTimestamp,
    formatDay,
  } from "$lib/workspace/display-format.svelte";

  /** The period as a list, day by day. Empty days stay visible but quiet. */
  let {
    days,
    byDay,
    today,
    now,
    onselect,
  }: {
    days: string[];
    byDay: Map<string, AgendaEvent[]>;
    today: string;
    now: number;
    onselect: (event: AgendaEvent) => void;
  } = $props();

  const all = $derived(days.flatMap((day) => byDay.get(day) ?? []));
  const hasNow = $derived(
    all.some(
      (event) =>
        event.kind === "class" &&
        eventTimestamp(event) <= now &&
        endTimestamp(event) >= now,
    ),
  );
  const next = $derived(
    hasNow ? undefined : all.find((event) => eventTimestamp(event) > now),
  );
</script>

<div class="agenda">
  {#each days as day, index (day)}
    {@const items = byDay.get(day) ?? []}
    <section
      class="day enter"
      style:--i={index}
      class:empty={!items.length}
      aria-label={formatDay(day, {
        weekday: "long",
        day: "numeric",
        month: "long",
      })}
    >
      <h2 class:today={day === today}>
        <span class="num date">{formatDay(day, { day: "numeric" })}</span>
        <span class="label">
          <span class="weekday">{formatDay(day, { weekday: "long" })}</span>
          {#if ["Today", "Tomorrow", "Yesterday"].includes(dayLabel(day, today))}
            <span class="rel"
              ><span class="rel-dot" aria-hidden="true">· </span>{dayLabel(
                day,
                today,
              )}</span
            >
          {/if}
        </span>
      </h2>
      {#if items.length}
        <Departures
          dense
          events={items}
          {now}
          {next}
          label={t("Items on {value1}", {
            value1: formatDay(day, {
              weekday: "long",
              day: "numeric",
              month: "long",
            }),
          })}
          {onselect}
        />
      {:else}
        <p class="nothing">{t("Nothing scheduled")}</p>
      {/if}
    </section>
  {/each}
</div>

<style>
  .agenda {
    display: grid;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow: hidden;
  }
  .day {
    display: grid;
    grid-template-columns: 9rem minmax(0, 1fr);
    align-items: start;
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
  }
  .day + .day {
    border-top: 1px solid var(--line);
  }
  h2 {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin: 0;
    padding-top: var(--space-2);
    font-size: var(--text-sm);
    font-weight: 500;
  }
  .date {
    min-width: 1.5rem;
    font-size: var(--text-md);
    font-weight: 600;
  }
  .today .date {
    color: var(--accent-ink);
  }
  .label {
    display: grid;
    gap: 0.0625rem;
  }
  .rel {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 400;
  }
  .rel-dot {
    display: none;
  }
  .nothing {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .empty h2 {
    color: var(--fg-muted);
  }
  @media (max-width: 40rem) {
    /* A phone has no room for a frame inside the page's own margins: the
       days sit on the page, parted by space and a hairline. */
    .agenda {
      border: 0;
      border-radius: 0;
      background: none;
      overflow: visible;
    }
    .day {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
      padding: var(--space-4) 0;
    }
    .day:first-child {
      padding-top: 0;
    }
    /* The day's name lines up with the times in its rows. */
    h2 {
      padding: 0 var(--row-inset);
    }
    .label {
      display: inline-flex;
      align-items: baseline;
      gap: var(--space-1);
    }
    .rel-dot {
      display: inline;
    }
  }
</style>
