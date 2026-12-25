<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import { courseLine, lineStyle } from "$lib/components/course/courses.svelte";
  import { formatJakartaTime, minutesOf, type AgendaEvent } from "../data";
  import { courseOf, timeRange } from "$lib/workspace/display-format.svelte";
  import { lanes } from "../schedule/schedule";

  /**
   * One day drawn to scale: classes as segments at their real start and
   * length, deadlines as flags at their due time, and a live now cursor.
   */
  let {
    events,
    now,
    onselect,
  }: {
    events: AgendaEvent[];
    now: number;
    onselect: (event: AgendaEvent) => void;
  } = $props();

  const range = $derived.by(() => {
    let start = 7 * 60;
    let end = 18 * 60;
    for (const event of events) {
      const from = minutesOf(event.time);
      const to = event.endTime ? minutesOf(event.endTime) : from;
      start = Math.min(start, Math.floor(from / 60) * 60);
      end = Math.max(end, Math.ceil((to + 1) / 60) * 60);
    }
    end = Math.min(end, 24 * 60);
    // A long day is labelled every other hour; an even span of hours lets
    // those labels land evenly on both ends instead of leaving one wide gap.
    const span = (end - start) / 60;
    if (span > 12 && span % 2 === 1) {
      if (start >= 60) start -= 60;
      else end += 60;
    }
    return { start, end };
  });
  const hours = $derived(
    Array.from(
      { length: (range.end - range.start) / 60 + 1 },
      (_, index) => range.start / 60 + index,
    ),
  );
  /** Label every other hour when the day runs long. */
  const labelStep = $derived(hours.length > 13 ? 2 : 1);
  const labelled = (index: number) => index % labelStep === 0;
  const x = (minute: number) =>
    ((minute - range.start) / (range.end - range.start)) * 100;
  const classes = $derived(events.filter((event) => event.kind === "class"));
  /** Overlapping classes share the track in lanes instead of covering each other. */
  const placed = $derived(lanes(classes));
  const laneCount = $derived(Math.max(1, ...placed.map((item) => item.lanes)));
  const deadlines = $derived(
    events.filter((event) => event.kind === "deadline"),
  );
  const nowMinute = $derived(minutesOf(formatJakartaTime(new Date(now))));
  const showNow = $derived(nowMinute >= range.start && nowMinute <= range.end);
  /** Hour labels give way to the now tag by distance on screen, not by
   *  minutes, so a narrow ribbon hides the ones the tag would cover. */
  let hoursWidth = $state(0);
  const coveredByNow = (hour: number) =>
    showNow &&
    hoursWidth > 0 &&
    (Math.abs(x(nowMinute) - x(hour * 60)) / 100) * hoursWidth < 36;
  const label = (event: AgendaEvent) =>
    `${event.title}, ${timeRange(event)}${event.location ? `, ${event.location}` : ""}`;
</script>

<div class="ribbon" role="group" aria-label={t("Today drawn to scale")}>
  <div class="hours" aria-hidden="true" bind:clientWidth={hoursWidth}>
    {#each hours as hour, index (hour)}
      {#if labelled(index)}
        <span
          class="hour num"
          class:covered={coveredByNow(hour)}
          style:left={`${x(hour * 60)}%`}>{String(hour).padStart(2, "0")}</span
        >
      {/if}
    {/each}
    {#if showNow}
      <span
        class="now-label num cursor-in"
        style:left={`clamp(0.625rem, ${x(nowMinute)}%, calc(100% - 0.625rem))`}
        style:--i={0}>{formatJakartaTime(new Date(now))}</span
      >
    {/if}
  </div>
  <div class="track" style:--lanes={laneCount}>
    {#each hours as hour (hour)}
      <span class="tick" style:left={`${x(hour * 60)}%`} aria-hidden="true"
      ></span>
    {/each}
    {#if showNow}
      <span
        class="past grow-x"
        style:width={`calc(var(--end) + ${x(nowMinute)}%)`}
        aria-hidden="true"
      ></span>
    {/if}
    {#each placed as item, index (item.event.id)}
      {@const event = item.event}
      {@const from = item.start}
      {@const to = item.end}
      <Tooltip label={label(event)}>
        {#snippet trigger(props)}
          <button
            {...props}
            type="button"
            class="segment course-tone grow-x"
            style={lineStyle(courseOf(event))}
            style:--i={index + 1}
            style:left={`${x(from)}%`}
            style:width={`${x(to) - x(from)}%`}
            style:--lane={item.lane}
            style:--of={item.lanes}
            aria-label={label(event)}
            onclick={() => onselect(event)}
          >
            <span>{courseLine(courseOf(event)).code}</span>
          </button>
        {/snippet}
      </Tooltip>
    {/each}
    {#each deadlines as event, index (event.id)}
      <Tooltip
        label={t("{value1}, due {value2}", {
          value1: event.title,
          value2: event.time,
        })}
      >
        {#snippet trigger(props)}
          <button
            {...props}
            type="button"
            class="flag course-tone drop-in"
            style={lineStyle(courseOf(event))}
            style:--i={index}
            style:left={`${x(minutesOf(event.time))}%`}
            aria-label={t("{value1}, due {value2}", {
              value1: event.title,
              value2: event.time,
            })}
            onclick={() => onselect(event)}
          >
            <Icon name="flag" weight="fill" size={16} />
          </button>
        {/snippet}
      </Tooltip>
    {/each}
    {#if showNow}
      <span
        class="now cursor-in"
        style:left={`${x(nowMinute)}%`}
        style:--i={0}
        aria-hidden="true"
      ></span>
    {/if}
  </div>
</div>

<style>
  /* Drawn like a ruler: the scale starts and ends a little inside the
     track, so its first and last hours, and a flag on either, stay on it. */
  .ribbon {
    --track: 3rem;
    --end: 0.875rem;
  }
  .hours {
    position: relative;
    height: 1.75rem;
    margin-inline: var(--end);
  }
  .hour {
    position: absolute;
    top: 0;
    translate: -50% 0;
    color: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .hour.covered {
    visibility: hidden;
  }

  .track {
    /* One lane is 48px; overlapping classes take a 32px lane each. */
    --track-h: max(var(--track), calc(var(--lanes, 1) * 2rem + 0.5rem));
    position: relative;
    isolation: isolate;
    height: var(--track-h);
    margin-inline: var(--end);
  }
  .track::before {
    content: "";
    position: absolute;
    inset: 0 calc(var(--end) * -1);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .tick {
    position: absolute;
    top: 0.375rem;
    bottom: 0.375rem;
    width: 1px;
    background: var(--line);
  }
  .past {
    position: absolute;
    inset: 0 auto 0 calc(var(--end) * -1);
    border-radius: var(--radius-sm) 0 0 var(--radius-sm);
    background: repeating-linear-gradient(
      135deg,
      transparent 0 5px,
      color-mix(in oklch, var(--fg) 5%, transparent) 5px 6px
    );
  }
  .segment {
    container-type: inline-size;
    position: absolute;
    z-index: 1;
    top: calc(0.25rem + (100% - 0.5rem) * var(--lane, 0) / var(--of, 1));
    height: calc((100% - 0.5rem) / var(--of, 1) - 2px);
    display: flex;
    align-items: center;
    min-width: 0.5rem;
    padding: 0 var(--space-2);
    overflow: hidden;
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-xs);
    background: var(--course-fill);
    color: var(--course-ink);
    font: 600 var(--text-xs) / 1 var(--font-mono);
    white-space: nowrap;
    transition: filter var(--dur-1) var(--ease-out);
  }
  @media (hover: hover) {
    .segment:hover {
      filter: brightness(0.97) saturate(1.2);
    }
  }
  .segment span {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* Segments carry the course code; the room stays on the board, in the
     tooltip and in the label. Too narrow for the code, a segment stays a
     colour block. */
  @container (max-width: 1.375rem) {
    .segment span {
      display: none;
    }
  }
  .flag {
    position: absolute;
    z-index: 2;
    top: -0.5rem;
    display: grid;
    place-items: center;
    width: 1.625rem;
    height: 1.625rem;
    translate: -50% 0;
    border: 1px solid var(--course-edge);
    border-radius: 50%;
    background: var(--surface);
    color: var(--course-ink);
    box-shadow: var(--shadow-xs);
  }
  /* An invisible pad makes it easy to hit, 48px across on touch. */
  .flag::before {
    content: "";
    position: absolute;
    inset: -0.25rem;
  }
  @media (pointer: coarse) {
    .flag::before {
      inset: -0.6875rem;
    }
  }
  .flag::after {
    content: "";
    position: absolute;
    top: 100%;
    left: 50%;
    width: 1px;
    height: calc(var(--track-h) - 0.875rem);
    background: var(--course-edge);
  }
  .now {
    position: absolute;
    z-index: 3;
    top: -0.25rem;
    bottom: -0.25rem;
    width: 2px;
    translate: -1px 0;
    border-radius: var(--radius-2xs);
    background: var(--accent);
    /* Crosses a segment's course code without striking it through. */
    mix-blend-mode: var(--behind-text-blend);
    pointer-events: none;
  }
  .now-label {
    position: absolute;
    bottom: 0.4375rem;
    translate: -50% 0;
    padding: 0.125rem 0.3125rem;
    border-radius: var(--radius-xs);
    background: var(--accent);
    color: var(--accent-on);
    font-size: var(--text-2xs);
    font-weight: 600;
    line-height: 1.25;
    pointer-events: none;
  }
  @media (forced-colors: active) {
    .now {
      forced-color-adjust: none;
      background: Highlight;
    }
    .now-label {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
    .segment,
    .flag {
      border-color: CanvasText;
    }
  }
</style>
