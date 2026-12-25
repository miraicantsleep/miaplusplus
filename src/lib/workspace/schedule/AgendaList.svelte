<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { navigating } from "$app/state";
  import { t } from "$lib/i18n/locale.svelte";
  import { addDays, type AgendaEvent } from "../data";
  import {
    dayLabel,
    formatDay,
    isAhead,
    longDate,
  } from "../display-format.svelte";
  import Departures from "../today/Departures.svelte";
  import { stuckHeight } from "./schedule";

  /** The week as one list, day by day. A day with nothing on it says so on
   *  its band. */
  let {
    days,
    byDay,
    complete,
    today,
    now,
    jump = 0,
    onselect,
  }: {
    /** Bumped by the Today button: bring today back into view. */
    jump?: number;
    days: string[];
    byDay: Map<string, AgendaEvent[]>;
    /** Nothing is missing from `byDay`, so what is empty is free. */
    complete: boolean;
    today: string;
    now: number;
    onselect: (event: AgendaEvent) => void;
  } = $props();

  /** What comes next, in whichever week that is. A class that is on is the
   *  first of them itself, so nothing else is called next. */
  const next = $derived(
    [...byDay.values()].flat().find((event) => isAhead(event, now)),
  );

  const phone = new MediaQuery("(max-width: 47.99rem)");
  /** Yesterday, today and tomorrow go by that name before their date. */
  function near(day: string) {
    return day >= addDays(today, -1) && day <= addDays(today, 1);
  }

  let list = $state<HTMLElement>();
  /** Back from another page: the router puts the list where it was left, and
   *  only the Today button moves it from there. */
  const returned = navigating.type === "popstate";
  let opened = returned;
  /**
   * Like a calendar, the list opens on today and the Today button brings it
   * back there, its band right under whatever sticks to the top of the page.
   * On the week's first day that is simply the top of the page.
   */
  function showToday() {
    const day = list?.querySelector<HTMLElement>(`[data-day="${today}"]`);
    if (!day) return;
    const smooth =
      opened && !matchMedia("(prefers-reduced-motion: reduce)").matches;
    opened = true;
    let top = 0;
    if (day !== list?.firstElementChild) {
      // From the layout, not the boxes on screen, which the page's entrance
      // still moves.
      for (let node: HTMLElement | null = day; node;) {
        top += node.offsetTop;
        node = node.offsetParent as HTMLElement | null;
      }
      top -= stuckHeight();
    }
    window.scrollTo({ top, behavior: smooth ? "smooth" : "instant" });
  }
  // After the frame, so it lands after the router's own scroll to the top.
  $effect(() => {
    if (!jump && returned) return;
    const frame = requestAnimationFrame(showToday);
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="rows agenda" bind:this={list}>
  {#each days as day (day)}
    {@const items = byDay.get(day) ?? []}
    <section data-day={day} aria-label={formatDay(day, longDate)}>
      <h2 class="band">
        <span class="facts">
          {#if near(day)}
            <span class:today={day === today}>{dayLabel(day, today)}</span>
          {/if}
          <span class="num"
            >{formatDay(
              day,
              near(day) && phone.current
                ? { weekday: "short", day: "numeric", month: "short" }
                : longDate,
            )}</span
          >
        </span>
        {#if items.length}
          <span class="n num">{items.length}</span>
        {:else if complete}
          <span class="end">{t("Nothing scheduled")}</span>
        {/if}
      </h2>
      {#if items.length}
        <Departures
          bare
          events={items}
          {now}
          {next}
          label={t("Items on {value1}", { value1: formatDay(day, longDate) })}
          {onselect}
        />
      {/if}
    </section>
  {/each}
</div>

<style>
  .agenda {
    isolation: isolate;
    overflow: clip;
  }
  /* The day of the rows below stays in view while they scroll. */
  .band {
    position: sticky;
    z-index: 2;
    top: var(--stuck, 0px);
  }
  .today {
    color: var(--accent-ink);
  }
  /* As wide as this list is, a long room or time left stays on one line. */
  @container rows (min-width: 52rem) {
    section {
      --room-column: 12rem;
      --state-column: 12rem;
    }
  }
</style>
