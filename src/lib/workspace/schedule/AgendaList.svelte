<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { t } from "$lib/i18n/locale.svelte";
  import Departures from "../today/Departures.svelte";
  import { addDays, eventTimestamp, type AgendaEvent } from "../data";
  import {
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
  /** On a phone the rows reach the page's edges, so their text lines up
   *  with the headings above them. */
  const phone = new MediaQuery("(max-width: 40rem)");

  /** "Today", "Tomorrow" or "Yesterday"; nothing for any other day. */
  function relative(day: string) {
    if (day === today) return t("Today");
    if (day === addDays(today, 1)) return t("Tomorrow");
    if (day === addDays(today, -1)) return t("Yesterday");
    return "";
  }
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
          {#if relative(day)}
            <span class="rel"
              ><span class="rel-dot" aria-hidden="true">·</span>{relative(
                day,
              )}</span
            >
          {/if}
        </span>
      </h2>
      {#if items.length}
        <Departures
          dense
          flush={phone.current}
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
    /* A day break gets a little more room than the hairlines between
       rows, the same on both sides of its line, and the heading stays
       closer to its own rows than to the day before. */
    .day {
      grid-template-columns: minmax(0, 1fr);
      gap: 0;
      padding: 0 0 var(--space-2);
    }
    .day:last-child {
      padding-bottom: 0;
    }
    /* The day sits on its rows' grid: the date over the times, the
       weekday over the course tags. */
    h2 {
      display: grid;
      grid-template-columns: 3.5rem minmax(0, 1fr);
      column-gap: var(--space-3);
      /* No negative margin under the heading: a highlighted first row's
         tint would run into it. */
      padding: var(--space-4) 0 0;
    }
    .day:first-child h2 {
      padding-top: 0;
    }
    /* A tinted first row (now or next) keeps clear of the heading. */
    h2:has(+ :global(.board > li:first-child :is(.next, .now))) {
      padding-bottom: var(--space-1-5);
    }
    .label {
      display: inline-flex;
      align-items: baseline;
      gap: var(--space-1-5);
    }
    .rel {
      display: inline-flex;
      gap: var(--space-1-5);
    }
    .rel-dot {
      display: inline;
      color: var(--fg-faint);
    }
    /* An empty day's note sits under its weekday. */
    .nothing {
      padding: 0 0 0 calc(3.5rem + var(--space-3));
    }
  }
</style>
