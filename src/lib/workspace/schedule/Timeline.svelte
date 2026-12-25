<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { lineStyle } from "$lib/components/course/courses.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { isFinished } from "../assignments/status";
  import { formatJakartaTime, minutesOf, type AgendaEvent } from "../data";
  import { courseOf, formatDay, longDate } from "../display-format.svelte";
  import ClassBlock from "./ClassBlock.svelte";
  import { hourRange, hoursIn, lanes, placeFlags } from "./schedule";

  /**
   * The week as a Gantt chart: a row for each day, hours across, classes as
   * blocks at their real length and deadlines as flags at their due time.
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

  /** How wide the chart is on screen, and its hours alone. */
  let room = $state(0);
  let width = $state(0);
  /** With little room the hours are those of the classes, so their names fit,
   *  and what is due later stands after them. */
  const short = $derived(room < 1000);
  /** On a phone a flag says when, not what. */
  const tight = $derived(room < 580);
  const range = $derived(
    hourRange(
      days.flatMap((day) => byDay.get(day) ?? []),
      !short,
    ),
  );
  const hours = $derived(hoursIn(range));
  const x = (minute: number) =>
    ((minute - range.start) / (range.end - range.start)) * 100;
  const perMinute = $derived(width / (range.end - range.start) || 1);
  const wide = $derived(perMinute * 60 >= 50);
  const everyHour = $derived(perMinute * 60 >= 30);
  /** Close to the now tag an hour's label steps aside. */
  const covered = (hour: number) =>
    nowVisible &&
    Math.abs(nowMinute - hour * 60) * perMinute < (wide ? 50 : 40);

  /** Half a flag, then what its label takes beside it. */
  const half = $derived((tight ? 20 : 14) / perMinute);
  const name = (events: AgendaEvent[]) =>
    events.length > 1
      ? t("{many} deadlines", { many: events.length })
      : events[0].title;
  const labelLength = (events: AgendaEvent[]) =>
    tight ? 0 : (64 + Math.min(name(events).length * 7.6, 264)) / perMinute;

  const rows = $derived(
    days.map((day) => {
      const items = byDay.get(day) ?? [];
      const placed = lanes(items.filter((event) => event.kind === "class"));
      const flags = placeFlags(
        items.filter((event) => event.kind === "deadline"),
        range,
        half,
        labelLength,
        // Clear of the last hour, and as far from the edge as the dates.
        24 / perMinute,
      );
      return {
        day,
        placed,
        flags,
        lanes: Math.max(0, ...placed.map((item) => item.lanes)),
        lines: Math.max(0, ...flags.map((flag) => flag.line + 1)),
        /** Flags share the classes' line until a label would meet a class. */
        above: flags.some((flag) =>
          placed.some((item) => flag.from < item.end && item.start < flag.to),
        ),
      };
    }),
  );
  const nowMinute = $derived(minutesOf(formatJakartaTime(new Date(now))));
  const nowVisible = $derived(
    days.includes(today) && nowMinute >= range.start && nowMinute <= range.end,
  );
</script>

<div
  class="panel chart"
  class:short
  class:tight
  role="group"
  aria-label={t("Timeline")}
  bind:clientWidth={room}
>
  <div class="head" aria-hidden="true">
    <span class="zone">WIB</span>
    <div class="scale" bind:clientWidth={width}>
      {#each hours as hour, index (hour)}
        {#if (everyHour || index % 2 === 0) && !covered(hour)}
          <span class="hour num" style:left="{x(hour * 60)}%"
            >{String(hour).padStart(2, "0")}{wide ? ":00" : ""}</span
          >
        {/if}
      {/each}
      {#if nowVisible}
        <span class="now-tag num" style:left="{x(nowMinute)}%"
          >{formatJakartaTime(new Date(now))}</span
        >
      {/if}
    </div>
  </div>

  <div class="days">
    <div class="lines" aria-hidden="true">
      {#each hours as hour (hour)}
        <span style:left="{x(hour * 60)}%"></span>
      {/each}
    </div>
    {#each rows as row, rowIndex (row.day)}
      {@const isToday = row.day === today}
      <div class="day" class:today={isToday}>
        <button
          type="button"
          class="date"
          aria-current={isToday ? "date" : undefined}
          aria-label={t("{value1}, open in day view", {
            value1: formatDay(row.day, longDate),
          })}
          onclick={() => onday(row.day)}
        >
          <span class="weekday">{formatDay(row.day, { weekday: "short" })}</span
          >
          <span class="number num"
            >{formatDay(row.day, { day: "numeric" })}</span
          >
        </button>
        <div
          class="track"
          class:above={row.above}
          style:--lanes={row.lanes}
          style:--lines={row.lines}
        >
          {#if row.flags.length}
            <div class="flags">
              {#each row.flags as flag, index (flag.time)}
                {@const event = flag.events[0]}
                {@const many = flag.events.length}
                <!-- Several due at the same time share one flag that opens the day. -->
                <button
                  type="button"
                  class="flag tap course-tone drop-in"
                  class:before={flag.before}
                  style={lineStyle(courseOf(event))}
                  style:--i={rowIndex + index}
                  style:--line={flag.line}
                  style:left={flag.before ? undefined : `${x(flag.from)}%`}
                  style:right={flag.before ? `${100 - x(flag.to)}%` : undefined}
                  style:max-width="{x(flag.to) - x(flag.from)}%"
                  title={tight ? name(flag.events) : undefined}
                  aria-label={many > 1
                    ? t("{many} deadlines due {value2} WIB, open in day view", {
                        many,
                        value2: flag.time,
                      })
                    : t("{value1}, due {value2} WIB", {
                        value1: event.title,
                        value2: flag.time,
                      })}
                  onclick={() => (many > 1 ? onday(row.day) : onselect(event))}
                >
                  <span class="mark num"
                    ><Icon
                      name="flag"
                      weight="fill"
                      size={16}
                    />{#if tight && many > 1}{many}{/if}</span
                  >
                  <span class="label"
                    ><span class="due num">{flag.time}</span
                    >{#if !tight}{" "}<span
                        class={[
                          "title",
                          { struck: flag.events.every(isFinished) },
                        ]}>{name(flag.events)}</span
                      >{/if}</span
                  >
                </button>
              {/each}
            </div>
          {/if}
          {#if row.placed.length}
            <div class="classes">
              {#each row.placed as item, index (item.event.id)}
                <div
                  class="slot"
                  style:left="{x(item.start)}%"
                  style:width="{x(item.end) - x(item.start)}%"
                  style:--lane={item.lane}
                >
                  <ClassBlock
                    event={item.event}
                    index={rowIndex + index}
                    grow="grow-x"
                    {onselect}
                  />
                </div>
              {/each}
            </div>
          {/if}
          {#if isToday && nowVisible}
            <span
              class="now cursor-in"
              style:left="{x(nowMinute)}%"
              aria-hidden="true"
            ></span>
            <span
              class="now-dot"
              style:left="{x(nowMinute)}%"
              aria-hidden="true"
            ></span>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  /* The hours start clear of the dates and end a little inside the frame,
     so a flag or a label on the first or last hour stays on the chart. */
  .chart {
    --dates: calc(var(--inset) + var(--keyline));
    --start: calc(var(--dates) + var(--space-5));
    --end: var(--space-8);
    --lane-h: 4.5rem;
    --line-h: 2.25rem;
    isolation: isolate;
    overflow: clip;
    padding: 0;
  }
  .head {
    position: sticky;
    top: var(--stuck, 0px);
    z-index: 5;
    height: 2.75rem;
    padding-inline: var(--start) var(--end);
    border-bottom: 1px solid var(--line);
    background: var(--surface-2);
    color: var(--fg-muted);
  }
  .scale {
    position: relative;
    height: 100%;
  }
  .zone,
  .hour,
  .now-tag {
    position: absolute;
    top: 50%;
    translate: -50% -50%;
    font-size: var(--text-xs);
  }
  .zone {
    left: var(--inset);
    translate: 0 -50%;
  }
  .now-tag {
    padding: 0 var(--space-1-5);
    border-radius: var(--radius-xs);
    background: var(--accent);
    color: var(--accent-on);
    font-size: var(--text-2xs);
    font-weight: 600;
    line-height: 1.5rem;
  }
  .days {
    position: relative;
  }
  .lines {
    position: absolute;
    inset: 0 var(--end) 0 var(--start);
  }
  .lines span {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--line);
    opacity: 0.6;
  }
  .day {
    --row: var(--surface);
    display: grid;
    grid-template-columns: var(--start) minmax(0, 1fr);
    padding-inline-end: var(--end);
    background: var(--row);
  }
  .day + .day {
    border-top: 1px solid var(--line);
  }
  /* Not in oklch: a mix with white would pass through pink there. */
  .day.today {
    --row: color-mix(in oklab, var(--accent-soft) 45%, var(--surface));
  }
  .date {
    position: relative;
    z-index: 1;
    display: grid;
    align-content: center;
    width: var(--dates);
    padding: 0 0 0 var(--inset);
    border: 0;
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .date:hover {
    background: var(--hover);
  }
  .date:focus-visible {
    outline-offset: -3px;
  }
  .weekday {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    line-height: 1.25;
  }
  .number {
    font-size: var(--text-lg);
    font-weight: 600;
    line-height: 1.2;
    letter-spacing: -0.02em;
  }
  .today .number {
    color: var(--accent-ink);
  }
  .track {
    position: relative;
    display: grid;
    align-items: center;
    min-height: 5.5rem;
    padding-block: var(--space-2);
  }
  .flags,
  .classes {
    position: relative;
    grid-area: 1 / 1;
  }
  .above .classes {
    grid-row: 2;
  }
  .flags {
    height: calc(var(--lines) * var(--line-h));
  }
  .classes {
    height: calc(var(--lanes) * var(--lane-h));
  }
  .slot {
    position: absolute;
    z-index: 2;
    top: calc(var(--lane) * var(--lane-h));
    height: var(--lane-h);
    padding: 0.125rem 1px;
  }
  .slot:focus-within {
    z-index: 3;
  }
  .flag {
    position: absolute;
    z-index: 4;
    top: calc(var(--line) * var(--line-h));
    display: flex;
    align-items: center;
    gap: var(--space-1);
    height: var(--line-h);
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
  .flag.before {
    flex-direction: row-reverse;
  }
  /* The same flag as on the day ribbon. */
  .mark {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    min-width: 1.75rem;
    height: 1.75rem;
    padding-inline: var(--space-1);
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-pill);
    background: var(--surface);
    color: var(--course-ink);
    font-weight: 600;
  }
  /* On the row's own colour, so no line runs through the words. */
  .label {
    overflow: hidden;
    padding-inline: var(--space-1);
    text-overflow: ellipsis;
    background: var(--row);
  }
  .due {
    color: var(--course-ink);
    font-weight: 600;
  }
  /* What is due after the last hour stands past the end. */
  .short {
    --end: 3.75rem;
  }
  /* What a flag is for has no room here, so its time goes under it. */
  .tight {
    --line-h: 3rem;
  }
  .tight .flag {
    flex-direction: column;
    justify-content: center;
    gap: 0;
    width: 2.5rem;
    font-size: var(--text-2xs);
    line-height: 1.125rem;
  }
  .tight .label {
    padding: 0;
  }
  /* A finger leaves no line behind under what it pressed. */
  @media (hover: hover) {
    .flag:hover .title:not(.struck) {
      text-decoration: underline;
      text-underline-offset: 0.2em;
    }
  }
  /* Over the blocks, yet behind their text; the flags lie over it. */
  .now {
    position: absolute;
    z-index: 3;
    top: 0;
    bottom: 0;
    width: 2px;
    translate: -1px 0;
    background: var(--accent);
    mix-blend-mode: var(--behind-text-blend);
    pointer-events: none;
  }
  /* Separate sibling from `.now` so WebKitGTK does not clip the dot or its
     pulse ring to the 2px `mix-blend-mode` compositing surface. */
  .now-dot {
    position: absolute;
    z-index: 3;
    top: 0;
    width: 8px;
    height: 8px;
    translate: -50% -50%;
    border-radius: 50%;
    background: var(--accent);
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
  /* Every pixel goes to the hours: the whole day fits without scrolling. The
     dates take what their letters need, which a phone may set large, or a
     time on the first hour would lie over them. The head and the rows share
     one text size, so that `ch` is as wide in both. */
  @media (max-width: 47.99rem) {
    .chart {
      --start: calc(var(--inset) + 4.5ch + var(--space-1));
      --dates: calc(var(--start) - var(--space-3));
    }
  }
  @media (forced-colors: active) {
    .now,
    .now-dot,
    .now-tag {
      forced-color-adjust: none;
      background: Highlight;
    }
    .now-tag {
      color: HighlightText;
    }
  }
</style>
