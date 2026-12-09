<script lang="ts">
  import { isFinished } from "../assignments/status";
  import { t } from "$lib/i18n/locale.svelte";
  import { lineStyle } from "$lib/components/course/courses.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { type AgendaEvent } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { courseOf } from "$lib/workspace/display-format.svelte";

  /** Six weeks at a glance; any day opens in the day view. */
  let {
    days,
    month,
    byDay,
    today,
    onselect,
    onday,
  }: {
    days: string[];
    /** "YYYY-MM" of the month in view. */
    month: string;
    byDay: Map<string, AgendaEvent[]>;
    today: string;
    onselect: (event: AgendaEvent) => void;
    onday: (day: string) => void;
  } = $props();
  const limit = 3;
</script>

<div
  class="month"
  role="region"
  aria-label={formatDay(month + "-01", { month: "long", year: "numeric" })}
>
  <div class="weekdays" aria-hidden="true">
    {#each days.slice(0, 7) as day (day)}
      <span>{formatDay(day, { weekday: "short" })}</span>
    {/each}
  </div>
  {#each Array.from( { length: 6 }, (_, week) => days.slice(week * 7, week * 7 + 7) ) as week (week[0])}
    <div class="week">
      {#each week as day (day)}
        {@const items = byDay.get(day) ?? []}
        {@const outside = !day.startsWith(month)}
        <div class="cell" class:outside class:today={day === today}>
          <button
            type="button"
            class="date num"
            aria-current={day === today ? "date" : undefined}
            aria-label={`${formatDay(day, { weekday: "long", day: "numeric", month: "long" })}, ${items.length} ${items.length === 1 ? t("item") : t("items")}`}
            onclick={() => onday(day)}
            >{formatDay(day, { day: "numeric" })}</button
          >
          <div class="items">
            {#each items.slice(0, limit) as event (event.id)}
              <button
                type="button"
                class="item course-tone"
                class:deadline={event.kind === "deadline"}
                class:finished={isFinished(event)}
                style={lineStyle(courseOf(event))}
                title={`${event.title}, ${event.time}${isFinished(event) ? ` · ${t("Done")}` : ""}`}
                onclick={() => onselect(event)}
              >
                {#if event.kind === "deadline"}<Icon
                    name="flag"
                    weight="fill"
                    size={10}
                  />{:else}<span class="dot" aria-hidden="true"></span>{/if}
                <span class="num t">{event.time}</span>
                <span class="label">{event.title}</span>
              </button>
            {/each}
            {#if items.length > limit}
              <button type="button" class="more" onclick={() => onday(day)}
                >{items.length - limit} {t("more")}</button
              >
            {/if}
          </div>
          <!-- Kept on empty days too, so every date in a row sits at the
               same height whether or not dots follow it. -->
          <span class="dots" aria-hidden="true">
            {#each items.slice(0, 4) as event (event.id)}
              <span
                class="mini course-tone"
                class:deadline={event.kind === "deadline"}
                style={lineStyle(courseOf(event))}
              ></span>
            {/each}
          </span>
        </div>
      {/each}
    </div>
  {/each}
</div>

<style>
  .month {
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow: hidden;
  }
  .weekdays,
  .week {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
  }
  .weekdays {
    border-bottom: 1px solid var(--line);
    background: var(--surface-2);
  }
  .weekdays span {
    padding: var(--space-1-5) var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .week + .week {
    border-top: 1px solid var(--line);
  }
  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    min-height: 7rem;
    padding: var(--space-1-5);
  }
  .cell + .cell {
    border-left: 1px solid var(--line);
  }
  .outside {
    background: var(--surface-2);
  }
  .outside .date {
    color: var(--fg-muted);
  }
  .date {
    display: grid;
    place-items: center;
    width: 1.625rem;
    height: 1.625rem;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .date:hover {
    background: var(--hover);
  }
  .today .date {
    background: var(--accent);
    color: var(--accent-on);
    font-weight: 600;
  }
  .items {
    display: grid;
    gap: 2px;
  }
  .item,
  .more {
    display: flex;
    align-items: center;
    gap: 0.3125rem;
    min-width: 0;
    height: 1.5rem;
    padding: 0 0.3125rem;
    border: 0;
    border-radius: var(--radius-xs);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-2xs);
    text-align: start;
  }
  .item:hover,
  .more:hover {
    background: var(--hover);
  }
  .item :global(.icon) {
    color: var(--course-solid);
  }
  .dot {
    flex: none;
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: var(--radius-2xs);
    background: var(--course-solid);
  }
  .t {
    flex: none;
    color: var(--fg-muted);
  }
  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .more {
    color: var(--fg-muted);
    font-weight: 500;
  }
  .dots {
    display: none;
  }
  @media (max-width: 47.99rem) {
    .cell {
      position: relative;
      align-items: center;
      justify-content: center;
      min-height: 3.5rem;
    }
    .date::after {
      content: "";
      position: absolute;
      inset: 0;
    }
    .items {
      display: none;
    }
    .dots {
      display: flex;
      gap: 2px;
      height: 0.3125rem;
      pointer-events: none;
    }
    .mini {
      width: 0.3125rem;
      height: 0.3125rem;
      border-radius: 50%;
      background: var(--course-solid);
    }
    .mini.deadline {
      border-radius: var(--radius-2xs);
      rotate: 45deg;
    }
  }
  @media (pointer: coarse) and (max-width: 47.99rem) {
    .date {
      width: 2.5rem;
      height: 2.5rem;
    }
  }
  @media (forced-colors: active) {
    .today .date {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
    .dot,
    .mini {
      forced-color-adjust: none;
      background: CanvasText;
    }
  }
  /* Handed in: struck through, like a ticked-off list. */
  .finished .label {
    text-decoration: line-through;
    text-decoration-color: color-mix(in oklch, currentColor 60%, transparent);
  }
</style>
