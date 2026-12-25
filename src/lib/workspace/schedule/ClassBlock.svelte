<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { courseLine, lineStyle } from "$lib/components/course/courses.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import type { AgendaEvent } from "../data";
  import { courseOf, timeRange } from "../display-format.svelte";
  import { blockName } from "./schedule";

  /**
   * A class as a block of its course's colour, filling the place its hours
   * give it. The tooltip and the event sheet say what the block has no room
   * for.
   */
  let {
    event,
    index,
    grow,
    hours = false,
    onselect,
  }: {
    event: AgendaEvent;
    /** Its turn as the blocks of a view grow in. */
    index: number;
    /** The way time runs in the view. */
    grow: "grow-x" | "grow-y";
    /** Also says from when to when, where there is room. */
    hours?: boolean;
    onselect: (event: AgendaEvent) => void;
  } = $props();

  const code = $derived(courseLine(courseOf(event)).code);
  const label = $derived(
    `${event.title}, ${timeRange(event)} WIB${event.location ? t(", room {value1}", { value1: event.location }) : ""}`,
  );

  /** What a block gives up, in turn, until the rest fits: the hours, a size
   *  of the name, the room's own line, the end of a long name, then the name,
   *  since the code stands in for it. Where even that leaves no place for the
   *  room, the name comes back instead. Everything else goes whole, and the
   *  narrowest block has its colour alone. */
  const turns = [
    "",
    "no-hours",
    "small",
    "no-hours small",
    "no-hours small run-on",
    "no-hours small run-on cut",
    "no-name",
    "no-hours no-name",
    "no-hours no-room",
    "no-hours no-room small",
    "no-hours no-room small cut",
    "no-hours no-name no-room",
    "no-hours no-name no-room upright",
    "nothing",
  ];
  function fit(text: HTMLElement) {
    // Another language changes the names, not the size.
    void label;
    const measure = () => {
      const line = parseFloat(getComputedStyle(text).lineHeight);
      const [name, ...under] = [...text.children] as HTMLElement[];
      const height = text.clientHeight;
      for (const turn of turns) {
        text.dataset.fit = turn;
        const left =
          height - under.reduce((sum, part) => sum + part.offsetHeight, 0);
        const lines = Math.max(1, Math.floor(left / line));
        // Whole first: of a clamped name, newer Safari tells only what shows.
        text.style.setProperty("--name-lines", "none");
        const whole = name.offsetHeight;
        const narrow = [text, name].some(
          (part) => part.scrollWidth > part.clientWidth,
        );
        text.style.setProperty("--name-lines", `${lines}`);
        // With less than half of the block, what is left of it says too little.
        const named =
          whole <= name.offsetHeight ||
          (turn.endsWith("cut") && left >= height / 2);
        if (!narrow && named && text.scrollHeight <= height) break;
      }
    };
    const observer = new ResizeObserver(measure);
    observer.observe(text);
    void document.fonts?.ready.then(measure);
    return () => observer.disconnect();
  }
</script>

<Tooltip {label}>
  {#snippet trigger(props)}
    <button
      {...props}
      type="button"
      class={["block course-tone", grow]}
      style={lineStyle(courseOf(event))}
      style:--i={index}
      aria-label={label}
      onclick={() => onselect(event)}
    >
      <span class="text" {@attach fit}>
        <span class="name">{blockName(event)}</span>
        <span class="where"
          ><span class="code">{code}</span>
          <span class="room">{event.location ?? ""}</span></span
        >
        {#if hours}<span class="hours num">{timeRange(event)}</span>{/if}
      </span>
    </button>
  {/snippet}
</Tooltip>

<style>
  .block {
    display: block;
    width: 100%;
    height: 100%;
    padding: 0;
    overflow: hidden;
    container-type: size;
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-sm);
    background: var(--course-fill);
    color: var(--course-ink);
    text-align: start;
    transition: border-color var(--dur-1) var(--ease-out);
  }
  /* A finger leaves no hover behind on the class it pressed. */
  @media (hover: hover) {
    .block:hover {
      border-color: var(--course-solid);
    }
  }
  .block:focus-visible {
    outline-offset: 1px;
  }
  .text {
    display: block;
    height: calc(100% - var(--space-3));
    margin: var(--space-1-5) var(--space-2);
    overflow: hidden;
    font: 500 var(--text-2xs) / 1.125rem var(--font-sans);
  }
  .name {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--name-lines);
    line-clamp: var(--name-lines);
    color: var(--fg);
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .where,
  .hours {
    display: block;
  }
  .where {
    font-family: var(--font-mono);
  }
  /* A room takes a line of its own before it breaks in two; the hours, which
     the view shows as well, never do. */
  .room {
    display: inline-block;
    text-wrap: balance;
  }
  .text:global([data-fit~="run-on"]) .room {
    display: inline;
  }
  .hours {
    white-space: nowrap;
  }
  .code {
    font-weight: 600;
    letter-spacing: 0.02em;
  }
  .text:global([data-fit~="no-hours"]) .hours,
  .text:global([data-fit~="no-room"]) .room,
  .text:global([data-fit~="no-name"]) .name {
    display: none;
  }
  .text:global([data-fit~="small"]) .name {
    font-size: var(--text-2xs);
  }
  /* Without the name, the code stands in for it. */
  .text:global([data-fit~="no-name"]) .code {
    display: block;
    color: var(--fg);
    font-size: 1.1em;
  }
  .text:global([data-fit~="upright"]) .where {
    width: min-content;
    /* Not margin-inline: that runs down the page in upright text. */
    margin: 0 auto;
    /* No more than its capitals take, which is all there is room for. */
    overflow: hidden;
    line-height: 0.8;
    writing-mode: vertical-rl;
  }
  /* Hidden, not gone: a change of its size would have it measured again. */
  .text:global([data-fit="nothing"]) {
    visibility: hidden;
  }
  @container (max-width: 4.5rem) {
    .text {
      margin-inline: var(--space-1);
    }
  }
  @container (max-width: 3rem) {
    .text {
      margin-inline: var(--space-0-5);
    }
    .text:global([data-fit~="no-name"]) .code {
      font-size: 1em;
    }
  }
  @container (max-width: 1.25rem) {
    .text {
      margin-inline: 0;
    }
  }
</style>
