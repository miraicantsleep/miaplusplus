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
    jump = 0,
    onselect,
  }: {
    /** Bumped by the Today button: bring today back into view. */
    jump?: number;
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

  let list = $state<HTMLElement>();
  let opened = false;
  /**
   * Like a calendar, the list opens on today and the Today button brings it
   * back there. Today's heading lands a day break under whatever sticks to
   * the top of the page, its line tucked under that bar; on the week's
   * first day that is simply the top of the page.
   */
  /** How much of the top of the window stays covered once scrolled. */
  function stuckHeight() {
    let covered = 0;
    for (const bar of document.querySelectorAll<HTMLElement>(
      ".topbar, .page-header",
    )) {
      const style = getComputedStyle(bar);
      if (style.display === "none" || style.position !== "sticky") continue;
      covered = Math.max(covered, parseFloat(style.top) + bar.offsetHeight);
    }
    return covered;
  }
  function showToday() {
    const day = list?.querySelector<HTMLElement>(`[data-day="${today}"]`);
    if (!day) return;
    const smooth =
      opened && !matchMedia("(prefers-reduced-motion: reduce)").matches;
    opened = true;
    let top = 0;
    if (day !== list?.firstElementChild) {
      // From the layout, not the boxes on screen, which the page's and the
      // days' entrances still move.
      let at = 0;
      for (let node: HTMLElement | null = day; node;) {
        at += node.offsetTop;
        node = node.offsetParent as HTMLElement | null;
      }
      top = at + 1 - stuckHeight();
    }
    window.scrollTo({ top, behavior: smooth ? "smooth" : "instant" });
  }
  // After the frame, so it lands after the router's own scroll to the top.
  $effect(() => {
    void jump;
    const frame = requestAnimationFrame(showToday);
    return () => cancelAnimationFrame(frame);
  });

  /** "Today", "Tomorrow" or "Yesterday"; nothing for any other day. */
  function relative(day: string) {
    if (day === today) return t("Today");
    if (day === addDays(today, 1)) return t("Tomorrow");
    if (day === addDays(today, -1)) return t("Yesterday");
    return "";
  }
</script>

<div class="agenda" bind:this={list}>
  {#each days as day, index (day)}
    {@const items = byDay.get(day) ?? []}
    <section
      data-day={day}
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
    /* The list rhythm (see --list-row-space): a day's last row sits as
       far above the day's line as any row from its hairline, the day
       break opens above the next heading, and the heading sits as far
       above its first row's text as a row's text from its hairline. */
    .day {
      grid-template-columns: minmax(0, 1fr);
      gap: 0;
      padding: 0;
    }
    /* The day sits on its rows' grid: the date over the times, the
       weekday over the course tags. Its text is trimmed to the capitals
       and the baseline, so the break above it and the step under it are
       measured from its letters. */
    h2 {
      display: grid;
      grid-template-columns: 3.5rem minmax(0, 1fr);
      align-items: baseline;
      column-gap: var(--space-3);
      /* The first row pads its text for the air a line brings; the heading
         has none left under its baseline, so it takes that back. */
      margin-bottom: calc(var(--ink-air) * -1);
      padding: var(--list-break) 0 0;
      line-height: 1;
    }
    .date,
    .label {
      text-box: trim-both cap alphabetic;
    }
    .day:first-child h2 {
      padding-top: 0;
    }
    /* A tinted first row (now or next) has an edge of its own: the heading
       keeps a --space-2 clear of it. */
    h2:has(+ :global(.board > li:first-child :is(.next, .now))) {
      padding-bottom: calc(var(--space-2) + var(--ink-air));
    }
    .label {
      display: block;
    }
    .rel {
      margin-inline-start: var(--space-1-5);
    }
    .rel-dot {
      display: inline;
      margin-inline-end: var(--space-1-5);
      color: var(--fg-faint);
    }
    /* An empty day's note sits under its weekday, on a row's rhythm. */
    .nothing {
      padding: calc(var(--list-row-space) - var(--ink-air)) 0
        calc(var(--list-row-space) - var(--ink-air))
        calc(3.5rem + var(--space-3));
      line-height: 1.25;
    }
  }
</style>
