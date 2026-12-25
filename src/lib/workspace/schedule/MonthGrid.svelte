<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { courseLine, lineStyle } from "$lib/components/course/courses.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { isFinished } from "../assignments/status";
  import type { AgendaEvent } from "../data";
  import { courseOf, formatDay, longDate } from "../display-format.svelte";
  import { blockName } from "./schedule";

  /** A month at a glance; pressing a day opens it in the day view. */
  let {
    days,
    month,
    byDay,
    complete,
    today,
    onselect,
    onday,
  }: {
    /** Whole weeks, from the one the month begins in. */
    days: string[];
    /** "YYYY-MM" of the month in view. */
    month: string;
    byDay: Map<string, AgendaEvent[]>;
    /** Nothing is missing from `byDay`, so what is empty is free. */
    complete: boolean;
    today: string;
    onselect: (event: AgendaEvent) => void;
    onday: (day: string) => void;
  } = $props();

  const weeks = $derived(
    Array.from({ length: days.length / 7 }, (_, week) =>
      days.slice(week * 7, week * 7 + 7),
    ),
  );
  const free = $derived(
    complete && !days.some((day) => day.startsWith(month) && byDay.has(day)),
  );

  /** As much of a day as there is room for. A fuller day keeps its deadlines
   *  on show: classes come back every week, a deadline is there once. */
  function pick(items: AgendaEvent[], room: number) {
    const kept = [
      ...items.filter((event) => event.kind === "deadline"),
      ...items.filter((event) => event.kind === "class"),
    ].slice(0, room);
    return items.filter((event) => kept.includes(event));
  }
</script>

<div
  class="panel month"
  role="group"
  aria-label={formatDay(`${month}-01`, { month: "long", year: "numeric" })}
>
  <div class="weekdays" aria-hidden="true">
    {#each days.slice(0, 7) as day (day)}
      <span>{formatDay(day, { weekday: "short" })}</span>
    {/each}
  </div>
  {#if free}
    <p class="nothing">{t("Nothing scheduled")}</p>
  {/if}
  {#each weeks as week (week[0])}
    <div class="week">
      {#each week as day (day)}
        {@const items = byDay.get(day) ?? []}
        <!-- Three rows, or two and how many more there are. -->
        {@const rows = pick(items, items.length > 3 ? 2 : 3)}
        <div
          class="cell"
          class:outside={!day.startsWith(month)}
          class:today={day === today}
        >
          <button
            type="button"
            class="date num"
            aria-current={day === today ? "date" : undefined}
            aria-label={`${formatDay(day, longDate)}, ${items.length} ${items.length === 1 ? t("item") : t("items")}`}
            onclick={() => onday(day)}
            >{formatDay(day, { day: "numeric" })}</button
          >
          <div class="items">
            {#each rows as event (event.id)}
              {@const struck = isFinished(event)}
              <button
                type="button"
                class={["item course-tone", event.kind]}
                style={lineStyle(courseOf(event))}
                title={`${event.title}, ${event.time}${struck ? ` · ${t("Done")}` : ""}`}
                onclick={() => onselect(event)}
              >
                {#if event.kind === "deadline"}<Icon
                    name="flag"
                    weight="fill"
                    size={16}
                  />{/if}
                <span class="time num">{event.time}</span>
                <span class={["code", { struck }]} aria-hidden="true"
                  >{courseLine(courseOf(event)).code}</span
                >
                <span class={["title", { struck }]}>{blockName(event)}</span>
              </button>
            {/each}
            {#if items.length > rows.length}
              <button type="button" class="rest num" onclick={() => onday(day)}
                >{items.length - rows.length} {t("more")}</button
              >
            {/if}
          </div>
          <!-- What a phone shows instead of names. -->
          <span class="marks" aria-hidden="true">
            {#each pick(items, 3) as event (event.id)}
              <span class="course-tone" style={lineStyle(courseOf(event))}
                >{#if event.kind === "deadline"}<Icon
                    name="flag"
                    weight="fill"
                    size={12}
                  />{:else}<i></i>{/if}</span
              >
            {/each}
          </span>
        </div>
      {/each}
    </div>
  {/each}
</div>

<style>
  .month {
    isolation: isolate;
    overflow: clip;
    padding: 0;
  }
  .weekdays,
  .week {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
  }
  .weekdays {
    background: var(--surface-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .weekdays span {
    padding: var(--space-2-5) var(--space-4);
  }
  .week {
    border-top: 1px solid var(--line);
  }
  .nothing {
    margin: 0;
    padding: var(--space-3) var(--inset);
    border-top: 1px solid var(--line);
    color: var(--fg-muted);
    text-align: center;
  }
  .cell {
    container-type: inline-size;
    position: relative;
    display: grid;
    align-content: start;
    gap: var(--space-1);
    min-width: 0;
    min-height: 9rem;
    padding: var(--space-2);
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .cell + .cell {
    border-inline-start: 1px solid var(--line);
  }
  .outside {
    background: var(--surface-2);
  }
  .cell:has(.date:hover) {
    background: var(--hover);
  }
  /* The numbers start under the names of the weekdays; only today's stands in
     the middle of its circle. */
  .date {
    display: grid;
    justify-self: start;
    place-items: center start;
    min-width: 2rem;
    height: 2rem;
    padding: 0 0 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-base);
    font-weight: 500;
  }
  /* The whole day is the way into it, around what is on it. */
  .date::after {
    content: "";
    position: absolute;
    inset: 0;
  }
  .date:focus-visible {
    outline: none;
  }
  .date:focus-visible::after {
    outline: 2px solid var(--ring);
    outline-offset: -3px;
  }
  .outside .date {
    color: var(--fg-muted);
  }
  .today .date {
    place-items: center;
    padding: 0;
    background: var(--accent);
    color: var(--accent-on);
    font-weight: 600;
  }
  .items {
    position: relative;
    display: grid;
    gap: var(--space-1);
    min-width: 0;
    pointer-events: none;
  }
  .item,
  .rest {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    min-width: 0;
    height: 1.75rem;
    padding: 0 var(--space-2);
    border: 1px solid transparent;
    border-radius: var(--radius-xs);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-xs);
    text-align: start;
    pointer-events: auto;
    transition: border-color var(--dur-1) var(--ease-out);
  }
  .item.class {
    border-color: var(--course-edge);
    background: var(--course-fill);
  }
  .item.deadline {
    border-color: var(--course-edge);
    background: var(--surface);
  }
  /* A finger leaves no hover behind on the item it pressed. */
  @media (hover: hover) {
    .item:hover {
      border-color: var(--course-solid);
    }
  }
  .item :global(.icon) {
    color: var(--course-ink);
  }
  .time {
    display: none;
    color: var(--course-ink);
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .rest {
    justify-self: start;
    color: var(--fg-muted);
    font-weight: 500;
  }
  .rest:hover {
    color: var(--fg);
  }
  @container (min-width: 12rem) {
    .time {
      display: inline;
    }
  }
  /* A narrow day has no room for a name, so its course's code stands in, as
     in the week. The name is still read out. */
  .code {
    display: none;
    font: 600 var(--text-2xs) / 1 var(--font-mono);
    letter-spacing: 0.02em;
  }
  @container (max-width: 6.99rem) {
    .code {
      display: inline;
    }
    .title {
      position: absolute;
      width: 1px;
      height: 1px;
      clip-path: inset(50%);
    }
  }
  .marks {
    display: none;
  }
  @media (max-width: 47.99rem) {
    .weekdays span {
      padding-inline: 0;
      text-align: center;
    }
    .cell {
      justify-items: center;
      min-height: 4.5rem;
      padding-inline: 0;
    }
    .date {
      justify-self: center;
      place-items: center;
      min-width: 2.25rem;
      height: 2.25rem;
      padding: 0;
    }
    .items {
      display: none;
    }
    .marks {
      display: flex;
      align-items: center;
      gap: var(--space-0-5);
      height: 0.75rem;
      pointer-events: none;
    }
    .marks span {
      display: grid;
      color: var(--course-solid);
    }
    .marks i {
      width: 0.4375rem;
      height: 0.4375rem;
      border-radius: 50%;
      background: currentColor;
    }
  }
  @media (forced-colors: active) {
    .today .date {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
  }
</style>
