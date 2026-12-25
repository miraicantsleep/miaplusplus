<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { lineStyle } from "$lib/components/course/courses.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { isFinished } from "../assignments/status";
  import { formatJakartaTime, minutesOf, type AgendaEvent } from "../data";
  import {
    courseOf,
    formatDay,
    isAhead,
    longDate,
    standing,
  } from "../display-format.svelte";
  import ClassBlock from "./ClassBlock.svelte";
  import DayClass from "./DayClass.svelte";
  import { hourRange, hoursIn, lanes } from "./schedule";

  /**
   * Days across, hours down: every class at its real start and length, with
   * what is due under its date. One day alone gets the whole width.
   */
  let {
    days,
    byDay,
    complete,
    today,
    now,
    onselect,
    onday,
  }: {
    days: string[];
    byDay: Map<string, AgendaEvent[]>;
    /** Nothing is missing from `byDay`, so what is empty is free. */
    complete: boolean;
    today: string;
    now: number;
    onselect: (event: AgendaEvent) => void;
    onday: (day: string) => void;
  } = $props();

  const single = $derived(days.length === 1);
  const columns = $derived(
    days.map((day) => {
      const items = byDay.get(day) ?? [];
      return {
        day,
        placed: lanes(items.filter((event) => event.kind === "class")),
        due: items.filter((event) => event.kind === "deadline"),
      };
    }),
  );
  const anyDue = $derived(columns.some((column) => column.due.length));
  const free = $derived(
    complete &&
      columns.every((column) => !column.placed.length && !column.due.length),
  );
  /** A day shows three deadlines, or two and the way to the rest. */
  const shownDue = (due: AgendaEvent[]) =>
    due.length > 3 ? due.slice(0, 2) : due;

  const range = $derived(
    hourRange(
      days.flatMap((day) => byDay.get(day) ?? []),
      false,
    ),
  );
  const hours = $derived(hoursIn(range));
  /** Hours from the top of the grid. */
  const y = (minute: number) => (minute - range.start) / 60;
  const nowMinute = $derived(minutesOf(formatJakartaTime(new Date(now))));
  const nowVisible = $derived(
    days.includes(today) && nowMinute >= range.start && nowMinute <= range.end,
  );
  /** The class that is on, or the next one today. */
  const next = $derived(
    columns
      .find((column) => column.day === today)
      ?.placed.find((item) => isAhead(item.event, now))?.event,
  );
</script>

{#snippet chip(event: AgendaEvent, index: number)}
  {@const struck = isFinished(event)}
  <button
    type="button"
    class="chip tap course-tone drop-in"
    style={lineStyle(courseOf(event))}
    style:--i={index}
    title={t("{value1}, due {value2}", {
      value1: event.title,
      value2: event.time,
    }) + (struck ? ` · ${t("Done")}` : "")}
    onclick={() => onselect(event)}
  >
    <span class="due-time num"
      ><Icon name="flag" weight="fill" size={16} />{event.time}</span
    >
    <span class={["due-title", { struck }]}>{event.title}</span>
  </button>
{/snippet}

{#snippet date(day: string)}
  <span class="weekday">{formatDay(day, { weekday: "short" })}</span>
  <span class="date num">{formatDay(day, { day: "numeric" })}</span>
{/snippet}

<div
  class="panel calendar"
  class:single
  style:--days={days.length}
  style:--hours={hours.length - 1}
>
  {#if single}
    {@const { day, due } = columns[0]}
    <div class="head">
      <span class="gutter" aria-hidden="true">WIB</span>
      <div class="day" class:today={day === today}>
        <h2 class="heading" aria-label={formatDay(day, longDate)}>
          {@render date(day)}
        </h2>
        {#if due.length}
          <div class="due" role="group" aria-label={t("Deadlines")}>
            {#each due as event, index (event.id)}
              {@render chip(event, index)}
            {/each}
          </div>
        {:else if free}
          <p>{t("Nothing scheduled")}</p>
        {/if}
      </div>
    </div>
  {:else}
    <div class="head">
      <span class="gutter" aria-hidden="true">WIB</span>
      {#each days as day (day)}
        <button
          type="button"
          class="day"
          class:today={day === today}
          aria-current={day === today ? "date" : undefined}
          aria-label={t("{value1}, open in day view", {
            value1: formatDay(day, longDate),
          })}
          onclick={() => onday(day)}>{@render date(day)}</button
        >
      {/each}
    </div>
    {#if anyDue}
      <div class="due-strip">
        <span class="gutter"><span>{t("Due")}</span></span>
        {#each columns as { day, due }, columnIndex (day)}
          <!-- Far from its date in reading order, so the group says the day. -->
          <div
            class="due"
            role={due.length ? "group" : undefined}
            aria-label={due.length ? formatDay(day, longDate) : undefined}
          >
            {#each shownDue(due) as event, index (event.id)}
              {@render chip(event, columnIndex + index)}
            {/each}
            {#if due.length > 3}
              <button
                type="button"
                class="rest tap num"
                onclick={() => onday(day)}>{due.length - 2} {t("more")}</button
              >
            {/if}
            {#if due.length}
              {@const event = due[0]}
              <!-- A phone's column has room for one flag. -->
              <button
                type="button"
                class="mark course-tone"
                style={lineStyle(courseOf(event))}
                aria-label={due.length > 1
                  ? t("{many} deadlines, open in day view", {
                      many: due.length,
                    })
                  : t("{value1}, due {value2} WIB", {
                      value1: event.title,
                      value2: event.time,
                    })}
                onclick={() => (due.length > 1 ? onday(day) : onselect(event))}
              >
                <span class="num"
                  ><Icon
                    name="flag"
                    weight="fill"
                    size={16}
                  />{#if due.length > 1}{due.length}{/if}</span
                >
              </button>
            {/if}
          </div>
        {/each}
      </div>
    {:else if free}
      <p class="nothing">{t("Nothing scheduled")}</p>
    {/if}
  {/if}

  <div class="body">
    <div class="gutter" aria-hidden="true">
      {#each hours as hour (hour)}
        {#if !nowVisible || Math.abs(nowMinute - hour * 60) >= 20}
          <span class="hour num" style:--at={y(hour * 60)}
            >{String(hour).padStart(2, "0")}<span class="minutes">:00</span
            ></span
          >
        {/if}
      {/each}
      {#if nowVisible}
        <span class="now-tag num" style:--at={y(nowMinute)}
          >{formatJakartaTime(new Date(now))}</span
        >
      {/if}
    </div>
    {#each columns as column, columnIndex (column.day)}
      {@const isToday = column.day === today}
      <div
        class="column"
        class:today={isToday && !single}
        role="list"
        aria-label={formatDay(column.day, longDate)}
      >
        {#if isToday && nowVisible}
          <span class="past" style:--at={y(nowMinute)} aria-hidden="true"
          ></span>
        {/if}
        {#each column.placed as item, index (item.event.id)}
          <div
            role="listitem"
            class="slot"
            style:--at={y(item.start)}
            style:--span={(item.end - item.start) / 60}
            style:--lane={item.lane}
            style:--lanes={item.lanes}
          >
            {#if single}
              <DayClass
                event={item.event}
                {index}
                standing={isToday ? standing(item.event, now, next) : undefined}
                {now}
                {onselect}
              />
            {:else}
              <ClassBlock
                event={item.event}
                index={columnIndex + index}
                grow="grow-y"
                hours
                {onselect}
              />
            {/if}
          </div>
        {/each}
        {#if isToday && nowVisible}
          <span
            class="now cursor-in"
            style:--at={y(nowMinute)}
            aria-hidden="true"
          ></span>
          <span class="now-dot" style:--at={y(nowMinute)} aria-hidden="true"
          ></span>
        {/if}
      </div>
    {/each}
    <div class="lines" aria-hidden="true">
      {#each hours as hour (hour)}
        <span style:--at={y(hour * 60)}></span>
      {/each}
    </div>
  </div>
</div>

<style>
  .calendar {
    --gutter: calc(var(--inset) + var(--keyline));
    --hour-h: 4rem;
    /* Room above the first hour and under the last for half their labels. */
    --air: var(--space-4);
    isolation: isolate;
    overflow: clip;
    padding: 0;
  }
  .head,
  .due-strip,
  .body {
    display: grid;
    grid-template-columns: var(--gutter) repeat(var(--days), minmax(0, 1fr));
  }
  .gutter {
    position: relative;
    padding-inline-start: var(--inset);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }

  .head {
    z-index: 5;
    align-items: center;
    border-bottom: 1px solid var(--line);
    background: var(--surface-2);
  }
  .day {
    display: grid;
    justify-items: center;
    padding: var(--space-2) 0;
    border: 0;
    border-inline-start: 1px solid var(--line);
    background: transparent;
    color: var(--fg);
    transition: background-color var(--dur-1) var(--ease-out);
  }
  button.day:hover {
    background: var(--hover);
  }
  .day:focus-visible {
    outline-offset: -3px;
  }
  .weekday {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 400;
    line-height: 1.25;
  }
  .date {
    display: grid;
    place-items: center;
    min-width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--radius-pill);
    font-size: var(--text-lg);
    font-weight: 600;
    line-height: 1;
    letter-spacing: -0.02em;
  }
  .today .date {
    background: var(--accent);
    color: var(--accent-on);
  }

  /* One day: its date stands over the tags of its classes, and what is due
     over their names, level with the date however much there is. */
  .single .day {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 5rem;
    padding: var(--space-3) var(--inset) var(--space-3) var(--space-4);
  }
  .single .head .gutter {
    display: grid;
    align-self: start;
    align-items: center;
    height: 5rem;
  }
  .heading {
    display: grid;
    flex: none;
    align-self: start;
    justify-items: center;
    width: calc(var(--keyline) - var(--space-3));
    margin: 0;
  }
  .single p {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-base);
  }

  .due-strip {
    border-bottom: 1px solid var(--line);
  }
  .due-strip .gutter {
    padding-top: var(--space-3);
  }
  .due {
    display: grid;
    align-content: start;
    gap: var(--space-1);
    min-width: 0;
    padding: var(--space-1);
  }
  .due-strip .due {
    border-inline-start: 1px solid var(--line);
  }
  .chip {
    display: grid;
    min-width: 0;
    padding: var(--space-1) var(--space-2) var(--space-1-5);
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--fg);
    font-size: var(--text-xs);
    line-height: 1.25rem;
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .chip:active {
    background: var(--course-fill);
  }
  /* A finger leaves no hover behind on the deadline it pressed. */
  @media (hover: hover) {
    .chip:hover {
      background: var(--course-fill);
    }
  }
  .due-time {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--course-ink);
    font-weight: 600;
  }
  .due-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .single .due {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: 0;
  }
  .single .chip {
    grid-template-columns: auto minmax(0, 1fr);
    align-content: center;
    align-items: start;
    gap: var(--space-2);
    max-width: 100%;
    min-height: var(--control-md);
    padding: var(--space-1-5) var(--space-3);
    font-size: var(--text-sm);
  }
  .single .due-title {
    white-space: normal;
  }
  .rest {
    min-height: 2rem;
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    text-align: start;
  }
  .rest:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .mark {
    display: none;
  }
  .nothing {
    margin: 0;
    padding: var(--space-3) var(--inset);
    border-bottom: 1px solid var(--line);
    color: var(--fg-muted);
    text-align: center;
  }

  .body {
    position: relative;
    height: calc(var(--hours) * var(--hour-h) + 2 * var(--air));
  }
  .hour,
  .now-tag,
  .past,
  .slot,
  .now,
  .now-dot,
  .lines span {
    position: absolute;
    top: calc(var(--air) + var(--at) * var(--hour-h));
  }
  .hour,
  .now-tag {
    translate: 0 -50%;
  }
  /* Above the dot, which large text would push over its last digit. */
  .now-tag {
    z-index: 4;
    margin-inline-start: calc(var(--space-1-5) * -1);
    padding: 0 var(--space-1-5);
    border-radius: var(--radius-xs);
    background: var(--accent);
    color: var(--accent-on);
    font-size: var(--text-2xs);
    font-weight: 600;
    line-height: 1.5rem;
  }
  .column {
    position: relative;
    border-inline-start: 1px solid var(--line);
  }
  .column.today {
    background: color-mix(in oklch, var(--accent-soft) 45%, transparent);
  }
  .lines {
    position: absolute;
    inset: 0 0 0 var(--gutter);
    pointer-events: none;
  }
  .lines span {
    inset-inline: 0;
    height: 1px;
    background: var(--line);
    opacity: 0.6;
  }
  .past {
    top: 0;
    width: 100%;
    height: calc(var(--air) + var(--at) * var(--hour-h));
    background: repeating-linear-gradient(
      135deg,
      transparent 0 6px,
      color-mix(in oklch, var(--fg) 4%, transparent) 6px 7px
    );
    pointer-events: none;
  }
  .slot {
    z-index: 2;
    left: calc(2px + (100% - 4px) * var(--lane) / var(--lanes));
    width: calc((100% - 4px) / var(--lanes));
    height: calc(var(--span) * var(--hour-h));
    padding: 1px;
  }
  .slot:focus-within {
    z-index: 3;
  }
  /* Over the classes, yet behind their text. */
  .now {
    z-index: 3;
    left: -1px;
    right: 0;
    height: 2px;
    translate: 0 -1px;
    background: var(--accent);
    mix-blend-mode: var(--behind-text-blend);
    pointer-events: none;
  }
  /* One day's classes are cards, whose words it would strike through: it
     passes behind them, and ends where they do. */
  .single .now {
    z-index: 1;
    right: 3px;
  }
  /* Separate sibling from `.now` so WebKitGTK does not clip the dot or its
     pulse ring to the 2px `mix-blend-mode` compositing surface. */
  .now-dot {
    z-index: 3;
    left: -5px;
    width: 8px;
    height: 8px;
    translate: 0 -50%;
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
  /* The dates stay in view beside the later hours, where that leaves room
     for the hours. */
  @media (min-width: 48rem), (min-height: 44rem) {
    .calendar:not(.single) .head {
      position: sticky;
      top: var(--stuck, 0px);
    }
  }
  /* A phone shows the whole week: hours without minutes, a flag for what is
     due, and the course codes in the blocks. */
  @media (max-width: 47.99rem) {
    .calendar {
      --gutter: calc(var(--inset) + var(--space-8));
    }
    .minutes {
      display: none;
    }
    .now-tag {
      left: var(--space-0-5);
      margin: 0;
      padding-inline: var(--space-1);
    }
    /* The name has the whole width, under its time. */
    .single .chip {
      grid-template-columns: minmax(0, 1fr);
      gap: 0;
      width: 100%;
    }
    .calendar:not(.single) {
      .date {
        min-width: 2.25rem;
        height: 2.25rem;
        font-size: 1.25rem;
      }
      .chip,
      .rest,
      .due-strip .gutter span {
        display: none;
      }
      .due {
        padding: 0;
      }
      .mark {
        display: grid;
        place-items: center;
        width: 100%;
        height: var(--target-touch);
        padding: 0;
        border: 0;
        background: transparent;
        color: var(--course-ink);
      }
      .mark span {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: var(--space-0-5);
        min-width: 1.75rem;
        height: 1.75rem;
        padding-inline: var(--space-1);
        border: 1px solid var(--course-edge);
        border-radius: var(--radius-pill);
        font-size: var(--text-xs);
        font-weight: 600;
      }
    }
  }
  @media (forced-colors: active) {
    .now,
    .now-dot,
    .now-tag,
    .today .date {
      forced-color-adjust: none;
      background: Highlight;
    }
    .now-tag,
    .today .date {
      color: HighlightText;
    }
  }
</style>
