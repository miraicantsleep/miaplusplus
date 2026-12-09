<script lang="ts">
  import { isFinished } from "../assignments/status";
  import { t } from "$lib/i18n/locale.svelte";
  import { lineStyle } from "$lib/components/course/courses.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { formatJakartaTime, minutesOf, type AgendaEvent } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { courseOf, timeRange } from "$lib/workspace/display-format.svelte";
  import { hourRange, lanes } from "./schedule";

  /**
   * A time grid: days across, hours down, every class at its real start and
   * length. Deadlines sit in a due strip above the hours.
   */
  let {
    days,
    byDay,
    today,
    now,
    onselect,
    onday,
  }: {
    days: string[];
    byDay: Map<string, AgendaEvent[]>;
    today: string;
    now: number;
    onselect: (event: AgendaEvent) => void;
    onday: (day: string) => void;
  } = $props();

  const single = $derived(days.length === 1);
  const all = $derived(days.flatMap((day) => byDay.get(day) ?? []));
  const range = $derived(hourRange(all, false));
  const hours = $derived(
    Array.from(
      { length: (range.end - range.start) / 60 },
      (_, index) => range.start / 60 + index,
    ),
  );
  const columns = $derived(
    days.map((day) => {
      const items = byDay.get(day) ?? [];
      return {
        day,
        placed: lanes(items.filter((event) => event.kind === "class")),
        deadlines: items.filter((event) => event.kind === "deadline"),
      };
    }),
  );
  const hasDeadlines = $derived(
    columns.some((column) => column.deadlines.length),
  );
  const y = (minute: number) =>
    ((minute - range.start) / (range.end - range.start)) * 100;
  const nowMinute = $derived(minutesOf(formatJakartaTime(new Date(now))));
  const nowVisible = $derived(
    days.includes(today) && nowMinute >= range.start && nowMinute <= range.end,
  );
</script>

<div
  class="grid"
  class:single
  style:--days={days.length}
  style:--hours={hours.length}
>
  <div class="head">
    <span class="gutter-head" aria-hidden="true">WIB</span>
    {#each days as day (day)}
      {@const isToday = day === today}
      <button
        type="button"
        class="day-head"
        class:today={isToday}
        aria-current={isToday ? "date" : undefined}
        aria-label={`${formatDay(day, { weekday: "long", day: "numeric", month: "long" })}${single ? "" : t(", open in day view")}`}
        disabled={single}
        onclick={() => onday(day)}
      >
        <span class="weekday"
          >{formatDay(day, { weekday: single ? "long" : "short" })}</span
        >
        <span class="date num">{formatDay(day, { day: "numeric" })}</span>
      </button>
    {/each}
  </div>

  {#if hasDeadlines}
    <div class="due-strip">
      <span class="gutter-head due-label">{t("Due")}</span>
      {#each columns as column, columnIndex (column.day)}
        <div class="due-cell">
          {#each column.deadlines as event, index (event.id)}
            <button
              type="button"
              class="due course-tone drop-in"
              class:finished={isFinished(event)}
              style:--i={columnIndex + index}
              style={lineStyle(courseOf(event))}
              title={t("{value1}, due {value2}", {
                value1: event.title,
                value2: event.time,
              }) + (isFinished(event) ? ` · ${t("Done")}` : "")}
              onclick={() => onselect(event)}
            >
              <Icon name="flag" weight="fill" size={10} />
              <span class="num">{event.time}</span>
              <span class="due-title">{event.title}</span>
            </button>
          {/each}
        </div>
      {/each}
    </div>
  {/if}

  <div class="body">
    <div class="gutter" aria-hidden="true">
      {#each hours as hour (hour)}
        <span class="num" style:top={`${y(hour * 60)}%`}
          >{String(hour).padStart(2, "0")}:00</span
        >
      {/each}
    </div>
    {#each columns as column, columnIndex (column.day)}
      {@const isToday = column.day === today}
      <div
        class="column"
        class:today={isToday}
        role="list"
        aria-label={formatDay(column.day, {
          weekday: "long",
          day: "numeric",
          month: "long",
        })}
      >
        {#each hours as hour (hour)}
          <span class="line" style:top={`${y(hour * 60)}%`} aria-hidden="true"
          ></span>
        {/each}
        {#if isToday && nowVisible}
          <span
            class="past"
            style:height={`${y(nowMinute)}%`}
            aria-hidden="true"
          ></span>
        {/if}
        {#each column.placed as item, index (item.event.id)}
          {@const event = item.event}
          {@const short = item.end - item.start < 60}
          <div
            role="listitem"
            class="slot"
            style:top={`${y(item.start)}%`}
            style:height={`${y(item.end) - y(item.start)}%`}
            style:--lane={item.lane}
            style:--lanes={item.lanes}
          >
            <button
              type="button"
              class="block course-tone grow-y"
              style:--i={columnIndex + index}
              class:short
              style={lineStyle(courseOf(event))}
              aria-label={`${event.title}, ${timeRange(event)} WIB${event.location ? t(", room {value1}", { value1: event.location }) : ""}`}
              onclick={() => onselect(event)}
            >
              <span class="block-time num">{timeRange(event)}</span>
              <span class="block-title">{event.title}</span>
              {#if !short && (event.courseCode || event.location)}<span
                  class="block-room"
                  >{[event.courseCode, event.location]
                    .filter(Boolean)
                    .join(" · ")}</span
                >{/if}
            </button>
          </div>
        {/each}
        {#if isToday && nowVisible}
          <span
            class="now cursor-in"
            style:top={`${y(nowMinute)}%`}
            aria-hidden="true"
          ></span>
          <span
            class="now-dot"
            style:top={`${y(nowMinute)}%`}
            aria-hidden="true"
          ></span>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .grid {
    --gutter: 3.5rem;
    --hour-h: 3.25rem;
    isolation: isolate;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow-x: auto;
    overflow-y: hidden;
  }
  .head,
  .due-strip,
  .body {
    display: grid;
    grid-template-columns: var(--gutter) repeat(var(--days), minmax(0, 1fr));
  }
  .head {
    border-bottom: 1px solid var(--line);
    background: var(--surface-2);
  }
  .gutter-head {
    display: grid;
    place-items: center;
    color: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .day-head {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1-5);
    height: 2.5rem;
    border: 0;
    border-left: 1px solid var(--line);
    background: transparent;
    color: var(--fg);
  }
  .day-head:not(:disabled):hover {
    background: var(--hover);
  }
  /* Header cells sit edge to edge, so the ring draws inside the cell. */
  .day-head:focus-visible {
    outline-offset: -2px;
  }
  .day-head:disabled {
    cursor: default;
  }
  .weekday {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .date {
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .day-head.today .date {
    display: inline-grid;
    place-items: center;
    min-width: 1.5rem;
    height: 1.5rem;
    padding-inline: 0.25rem;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: var(--accent-on);
  }
  .due-strip {
    border-bottom: 1px solid var(--line);
  }
  /* Level with the first chip: the cell's padding, then half of what the
     1.5rem chip has to spare around this label's line. */
  .due-label {
    align-self: start;
    padding-top: calc(var(--space-1) + (1.5rem - 1.5em) / 2);
  }
  .due-cell {
    display: grid;
    align-content: start;
    gap: 0.1875rem;
    min-width: 0;
    padding: var(--space-1);
    border-left: 1px solid var(--line);
  }
  .due {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    max-width: 100%;
    min-width: 0;
    height: 1.5rem;
    padding: 0 0.3125rem;
    overflow: hidden;
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-xs);
    background: var(--surface);
    color: var(--course-ink);
    font-size: var(--text-2xs);
    text-align: start;
  }
  .due:hover {
    background: var(--course-fill);
  }
  .due .num {
    font-weight: 600;
  }
  .due-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--fg);
  }
  .body {
    position: relative;
    height: calc(var(--hours) * var(--hour-h));
  }
  .gutter {
    position: relative;
  }
  .gutter span {
    position: absolute;
    right: var(--space-2);
    translate: 0 -50%;
    color: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .gutter span:first-child {
    translate: 0 0.125rem;
  }
  .column {
    position: relative;
    border-left: 1px solid var(--line);
  }
  .column.today {
    background: color-mix(in oklch, var(--accent-soft) 35%, transparent);
  }
  .line {
    position: absolute;
    left: 0;
    right: 0;
    height: 1px;
    background: var(--line);
    opacity: 0.7;
  }
  .past {
    position: absolute;
    inset: 0 0 auto;
    background: repeating-linear-gradient(
      135deg,
      transparent 0 6px,
      color-mix(in oklch, var(--fg) 4%, transparent) 6px 7px
    );
    pointer-events: none;
  }
  .slot {
    position: absolute;
    z-index: 2;
    left: calc(2px + (100% - 4px) * var(--lane) / var(--lanes));
    width: calc((100% - 4px) / var(--lanes));
    padding: 1px;
  }
  .slot:has(.block:hover),
  .slot:has(.block:focus-visible) {
    z-index: 3;
  }
  .block {
    display: flex;
    flex-direction: column;
    gap: 0.0625rem;
    width: 100%;
    height: 100%;
    padding: 0.25rem 0.375rem;
    overflow: hidden;
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-sm);
    background: var(--course-fill);
    color: var(--course-ink);
    text-align: start;
    transition: box-shadow var(--dur-1) var(--ease-out);
  }
  .block:hover {
    box-shadow: var(--shadow-popover);
  }
  .block-time {
    flex-shrink: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-2xs);
    font-weight: 500;
  }
  .block-title {
    flex-shrink: 0;
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    color: var(--fg);
    font-size: var(--text-xs);
    font-weight: 600;
    line-height: 1.25;
    /* A word wider than a narrow overlap lane breaks instead of being
       sliced off mid-letter at the block's edge. */
    overflow-wrap: anywhere;
  }
  .block.short {
    flex-direction: row;
    align-items: center;
    gap: var(--space-1);
  }
  .block.short .block-title {
    -webkit-line-clamp: 1;
    line-clamp: 1;
  }
  .block-room {
    flex-shrink: 0;
    margin-top: auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 500 var(--text-2xs) / 1.2 var(--font-mono);
  }
  .single .block {
    padding: var(--space-1-5) var(--space-2);
  }
  .single .block-title {
    font-size: var(--text-sm);
  }
  /* Over the classes, hovered ones too since it comes after them, yet
     behind their text; the sticky hour gutter on phones still covers it. */
  .now {
    position: absolute;
    left: -1px;
    right: 0;
    height: 2px;
    translate: 0 -1px;
    background: var(--accent);
    mix-blend-mode: var(--behind-text-blend);
    z-index: 3;
    pointer-events: none;
  }
  /* Separate sibling from `.now` so WebKitGTK does not clip the dot or its
     pulse ring to the 2px `mix-blend-mode` compositing surface. */
  .now-dot {
    position: absolute;
    left: -5px;
    width: 8px;
    height: 8px;
    translate: 0 -50%;
    border-radius: 50%;
    background: var(--accent);
    z-index: 3;
    pointer-events: none;
    animation:
      cursor-in var(--dur-3) var(--ease-out) 60ms both,
      pulse-ring 1.6s var(--ease-out) 600ms 2;
  }
  @media (prefers-reduced-motion: reduce) {
    .now-dot {
      animation: cursor-in var(--dur-3) var(--ease-out) 60ms both;
    }
  }
  @media (max-width: 47.99rem) {
    .grid {
      --gutter: 3rem;
      --hour-h: 3.25rem;
    }
    .grid:not(.single) .head,
    .grid:not(.single) .due-strip,
    .grid:not(.single) .body {
      min-width: calc(var(--gutter) + var(--days) * 7.5rem);
    }
    .grid:not(.single) .gutter-head,
    .grid:not(.single) .gutter {
      position: sticky;
      left: 0;
      z-index: 4;
      border-right: 1px solid var(--line);
    }
    .grid:not(.single) .head .gutter-head {
      background: var(--surface-2);
    }
    .grid:not(.single) .due-strip .gutter-head,
    .grid:not(.single) .gutter {
      background: var(--surface);
    }
    .grid:not(.single) .due-strip .gutter-head {
      align-self: stretch;
      align-content: start;
    }
    /* Beside the sticky gutter the dot starts at the column instead of
       straddling its edge, where the gutter would cover half of it. */
    .grid:not(.single) .gutter + .column .now-dot {
      left: 0;
    }
    .grid:not(.single) .block-title {
      -webkit-line-clamp: 2;
      line-clamp: 2;
    }
    .grid:not(.single) .day-head {
      flex-direction: column;
      gap: 0;
      height: 3rem;
    }
  }
  @media (forced-colors: active) {
    .now,
    .now-dot {
      forced-color-adjust: none;
      background: Highlight;
    }
  }
  /* Handed in: struck through, like a ticked-off list. */
  .finished .due-title {
    text-decoration: line-through;
    text-decoration-color: color-mix(in oklch, currentColor 60%, transparent);
  }
</style>
