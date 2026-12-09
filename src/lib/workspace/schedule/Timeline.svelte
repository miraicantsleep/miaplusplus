<script lang="ts">
  import { isFinished } from "../assignments/status";
  import { t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { courseLine, lineStyle } from "$lib/components/course/courses.svelte";
  import { formatJakartaTime, minutesOf, type AgendaEvent } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { courseOf, timeRange } from "$lib/workspace/display-format.svelte";
  import { byTime, hourRange, lanes } from "./schedule";

  /**
   * The week as a Gantt chart: one row per day, hours across, classes as
   * bars at their real length and deadlines as milestones.
   */
  let {
    days,
    byDay,
    today,
    now,
    onselect,
    onday,
    compact = false,
  }: {
    days: string[];
    byDay: Map<string, AgendaEvent[]>;
    today: string;
    now: number;
    onselect: (event: AgendaEvent) => void;
    onday: (day: string) => void;
    /** The week's shape at a glance: thin bars, flags without labels. */
    compact?: boolean;
  } = $props();

  const all = $derived(days.flatMap((day) => byDay.get(day) ?? []));
  const range = $derived(hourRange(all, true));
  const hours = $derived(
    Array.from(
      { length: (range.end - range.start) / 60 },
      (_, index) => range.start / 60 + index,
    ),
  );
  /** Horizontal position, leaving a gutter so end-of-day milestones fit. */
  const fraction = (minute: number) =>
    (minute - range.start) / (range.end - range.start);
  const x = (minute: number) =>
    `calc((100% - var(--end-gap)) * ${fraction(minute)})`;
  const w = (from: number, to: number) =>
    `calc((100% - var(--end-gap)) * ${fraction(to) - fraction(from)})`;
  const rows = $derived(
    days.map((day) => {
      const items = byDay.get(day) ?? [];
      const placed = lanes(items.filter((event) => event.kind === "class"));
      return {
        day,
        placed,
        deadlines: byTime(items.filter((event) => event.kind === "deadline")),
        laneCount: Math.max(1, ...placed.map((item) => item.lanes)),
      };
    }),
  );
  const nowMinute = $derived(minutesOf(formatJakartaTime(new Date(now))));
  const nowVisible = $derived(
    days.includes(today) && nowMinute >= range.start && nowMinute <= range.end,
  );
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex (The chart scrolls sideways on narrow screens.) -->
<div
  class="scroller"
  role="region"
  aria-label={t("Week timeline. Scroll sideways to see every hour.")}
  tabindex="0"
>
  <div class="gantt" class:compact style:--hours={hours.length}>
    <div class="head" aria-hidden="true">
      <span class="corner">WIB</span>
      <div class="scale">
        {#each hours as hour (hour)}
          <span
            class="hour num"
            class:covered={nowVisible &&
              nowMinute - hour * 60 > -45 &&
              nowMinute - hour * 60 < 70}
            style:left={x(hour * 60)}
            >{String(hour).padStart(2, "0")}{compact ? "" : ":00"}</span
          >
        {/each}
        {#if nowVisible}
          <span
            class="now-tag num"
            style:left={`clamp(1.4rem, (100% - var(--end-gap)) * ${fraction(nowMinute)}, calc(100% - 1.4rem))`}
            >{formatJakartaTime(new Date(now))}</span
          >
        {/if}
      </div>
    </div>

    {#each rows as row, rowIndex (row.day)}
      {@const isToday = row.day === today}
      <div class="row" class:today={isToday}>
        <button
          type="button"
          class="day"
          aria-current={isToday ? "date" : undefined}
          aria-label={t("{value1}, open in day view", {
            value1: formatDay(row.day, {
              weekday: "long",
              day: "numeric",
              month: "long",
            }),
          })}
          onclick={() => onday(row.day)}
        >
          <span class="weekday">{formatDay(row.day, { weekday: "short" })}</span
          >
          <span class="date num">{formatDay(row.day, { day: "numeric" })}</span>
        </button>
        <div
          class="track"
          style:--lanes={row.laneCount}
          class:has-deadlines={row.deadlines.length > 0}
        >
          {#each hours as hour (hour)}
            <span class="grid" style:left={x(hour * 60)} aria-hidden="true"
            ></span>
          {/each}
          {#each row.deadlines as group, index (group.time)}
            {@const event = group.events[0]}
            {@const many = group.events.length}
            {@const at = fraction(minutesOf(group.time)) * 100}
            <!-- Several due at the same time share one flag that opens the day. -->
            <button
              type="button"
              class="milestone course-tone drop-in"
              style:--i={rowIndex + index}
              class:flip={at > 72}
              class:finished={group.events.every(isFinished)}
              style={lineStyle(courseOf(event))}
              style:left={x(minutesOf(group.time))}
              aria-label={many > 1
                ? t("{many} deadlines due {value2} WIB, open in day view", {
                    many,
                    value2: group.time,
                  })
                : t("{value1}, due {value2} WIB", {
                    value1: event.title,
                    value2: event.time,
                  })}
              title={compact
                ? many > 1
                  ? t("{many} deadlines, due {value2}", {
                      many,
                      value2: group.time,
                    })
                  : t("{value1}, due {value2}", {
                      value1: event.title,
                      value2: event.time,
                    })
                : undefined}
              onclick={() => (many > 1 ? onday(row.day) : onselect(event))}
            >
              <span class="flag" aria-hidden="true"
                ><Icon
                  name="flag"
                  weight="fill"
                  size={compact ? 9 : 11}
                /></span
              >
              <span class="ms-label"
                ><span class="num">{group.time}</span>
                {many > 1 ? t("{many} deadlines", { many }) : event.title}</span
              >
            </button>
          {/each}
          {#each row.placed as item, index (item.event.id)}
            {@const event = item.event}
            <button
              type="button"
              class="bar course-tone grow-x"
              style:--i={rowIndex + index}
              style={lineStyle(courseOf(event))}
              style:left={x(item.start)}
              style:width={w(item.start, item.end)}
              style:--lane={item.lane}
              aria-label={`${event.title}, ${timeRange(event)} WIB${event.location ? t(", room {value1}", { value1: event.location }) : ""}`}
              onclick={() => onselect(event)}
            >
              <span class="bar-title">{event.title}</span>
              <span class="bar-meta num"
                ><span class="code"
                  >{event.courseCode ?? courseLine(courseOf(event)).code}</span
                >{event.location ?? event.time}</span
              >
            </button>
          {/each}
          {#if isToday && nowVisible}
            <span
              class="now cursor-in"
              style:left={x(nowMinute)}
              aria-hidden="true"
            ></span>
            <span class="now-dot" style:left={x(nowMinute)} aria-hidden="true"
            ></span>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .scroller {
    overflow-x: auto;
    overscroll-behavior: contain;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .scroller:focus-visible {
    outline-offset: 2px;
  }
  .gantt {
    --end-gap: 1.75rem;
    --label: 4.5rem;
    --lane-h: 2.625rem;
    --ms-h: 1.625rem;
    isolation: isolate;
    min-width: calc(var(--label) + var(--hours) * 3.25rem);
  }
  .gantt.compact {
    --label: 3.75rem;
    --lane-h: 1.5rem;
    --ms-h: 1.125rem;
    min-width: calc(var(--label) + var(--hours) * 2.25rem);
  }
  .compact .bar-meta,
  .compact .ms-label {
    display: none;
  }
  .compact .bar-title {
    font-size: var(--text-2xs);
  }
  .compact .day {
    flex-direction: row;
    align-items: baseline;
    justify-content: flex-start;
    gap: var(--space-1-5);
    padding-inline: var(--space-2-5);
  }
  .compact .date {
    font-size: var(--text-sm);
  }
  .compact .milestone {
    --flag-size: 0.875rem;
  }
  .head {
    position: sticky;
    top: 0;
    z-index: 5;
    display: grid;
    grid-template-columns: var(--label) minmax(0, 1fr);
    height: 2rem;
    border-bottom: 1px solid var(--line);
    background: var(--surface-2);
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
  }
  .corner {
    position: sticky;
    left: 0;
    z-index: 6;
    display: grid;
    place-items: center;
    border-right: 1px solid var(--line);
    background: var(--surface-2);
    color: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .scale {
    position: relative;
  }
  .hour {
    position: absolute;
    top: 50%;
    translate: 0.375rem -50%;
    color: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .now-tag {
    position: absolute;
    top: 50%;
    translate: -50% -50%;
    padding: 0.0625rem 0.3125rem;
    border-radius: var(--radius-xs);
    background: var(--accent);
    color: var(--accent-on);
    font-size: var(--text-3xs);
    font-weight: 600;
  }
  .row {
    display: grid;
    grid-template-columns: var(--label) minmax(0, 1fr);
    border-bottom: 1px solid var(--line);
  }
  .row:last-child {
    border-bottom: 0;
  }
  .row.today {
    background: color-mix(in oklch, var(--accent-soft) 45%, transparent);
  }
  .day {
    position: sticky;
    left: 0;
    z-index: 4;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 0.125rem;
    padding: 0 var(--space-3);
    border: 0;
    border-right: 1px solid var(--line);
    background: var(--surface);
    color: var(--fg);
    text-align: start;
  }
  .today .day {
    background: color-mix(in oklch, var(--accent-soft) 45%, var(--surface));
  }
  .day:hover {
    background: var(--hover);
  }
  /* The day column is flush with the scroller's edge and the rows beside
     it, so its ring draws inside rather than being cut off. */
  .day:focus-visible {
    outline-offset: -2px;
  }
  .weekday {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .date {
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1;
  }
  .today .date {
    color: var(--accent-ink);
  }
  .track {
    --top: var(--space-2);
    position: relative;
    min-height: calc(var(--lanes) * var(--lane-h) + var(--space-4));
  }
  .track.has-deadlines {
    --top: calc(var(--ms-h) + var(--space-2));
    min-height: calc(
      var(--lanes) * var(--lane-h) + var(--ms-h) + var(--space-4)
    );
  }
  .grid {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--line);
    opacity: 0.6;
  }
  .bar {
    position: absolute;
    z-index: 2;
    top: calc(var(--top) + var(--lane) * var(--lane-h));
    height: calc(var(--lane-h) - 0.25rem);
    display: grid;
    align-content: center;
    gap: 0.0625rem;
    min-width: 1.25rem;
    padding: 0 var(--space-2);
    overflow: hidden;
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-sm);
    background: var(--course-fill);
    color: var(--course-ink);
    text-align: start;
    transition:
      filter var(--dur-1) var(--ease-out),
      box-shadow var(--dur-1) var(--ease-out);
  }
  .bar:hover,
  .bar:focus-visible {
    box-shadow: var(--shadow-popover);
    z-index: 3;
  }
  .bar-title,
  .bar-meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bar-title {
    font-size: var(--text-xs);
    font-weight: 600;
    line-height: 1.25;
  }
  .bar-meta {
    font-size: var(--text-2xs);
    opacity: 0.85;
  }
  .milestone {
    position: absolute;
    z-index: 3;
    top: var(--space-1);
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    max-width: 16rem;
    height: var(--ms-h);
    padding: 0 var(--space-1-5) 0 0;
    /* Centres the flag on the due time. */
    translate: calc(var(--flag-size, 1.125rem) / -2) 0;
    border: 0;
    border-radius: var(--radius-xs);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
  .milestone.flip {
    flex-direction: row-reverse;
    translate: calc(-100% + 0.4375rem) 0;
    padding: 0 0 0 var(--space-1-5);
  }
  .milestone:hover .ms-label {
    text-decoration: underline;
  }
  /* The same deadline flag as the board and the day ribbon. */
  .flag {
    display: grid;
    flex: none;
    place-items: center;
    width: var(--flag-size, 1.125rem);
    height: var(--flag-size, 1.125rem);
    border: 1px solid var(--course-edge);
    border-radius: 50%;
    background: var(--surface);
    color: var(--course-ink);
  }
  .ms-label {
    overflow: hidden;
    text-overflow: ellipsis;
    padding: 0.0625rem 0.25rem;
    border-radius: var(--radius-xs);
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--line);
  }
  .hour.covered {
    visibility: hidden;
  }
  .code {
    margin-inline-end: var(--space-1);
    font: 600 var(--text-3xs) / 1 var(--font-mono);
    letter-spacing: 0.02em;
  }
  .ms-label .num {
    color: var(--course-ink);
    font-weight: 600;
  }
  /* Over the bars and flags, hovered ones too since it comes after them,
     yet behind their text; the sticky day column still covers it. */
  .now {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    translate: -1px 0;
    background: var(--accent);
    mix-blend-mode: var(--behind-text-blend);
    pointer-events: none;
    z-index: 3;
  }
  /* Separate sibling from `.now` so WebKitGTK does not clip the dot or its
     pulse ring to the 2px `mix-blend-mode` compositing surface. */
  .now-dot {
    position: absolute;
    top: 0;
    width: 6px;
    height: 6px;
    translate: -50% 0;
    border-radius: 50%;
    background: var(--accent);
    pointer-events: none;
    z-index: 3;
    animation:
      cursor-in var(--dur-3) var(--ease-out) 60ms both,
      pulse-ring 1.6s var(--ease-out) 600ms 2;
  }
  @media (prefers-reduced-motion: reduce) {
    .now-dot {
      animation: cursor-in var(--dur-3) var(--ease-out) 60ms both;
    }
  }
  @media (forced-colors: active) {
    .now,
    .now-dot {
      forced-color-adjust: none;
      background: Highlight;
    }
    .now-tag {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
    .bar {
      border-color: CanvasText;
    }
  }
  /* Handed in: struck through, like a ticked-off list. */
  .finished .ms-label {
    text-decoration: line-through;
    text-decoration-color: color-mix(in oklch, currentColor 60%, transparent);
  }
  @media (max-width: 47.99rem) {
    .gantt {
      --label: 3.5rem;
      min-width: calc(var(--label) + var(--hours) * 2.75rem);
    }
    .day {
      padding: 0 var(--space-2);
    }
  }
</style>
