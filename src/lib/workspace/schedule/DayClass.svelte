<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { eventTimestamp, type AgendaEvent } from "../data";
  import {
    courseOf,
    endTimestamp,
    relativeTime,
    timeRange,
    type Standing,
  } from "../display-format.svelte";

  /**
   * A class in the day view, as tall as it is long: which course, when, where
   * and, on the day itself, how long there is to go. A surface this large
   * stays graphite; the course's colour is in its tag.
   */
  let {
    event,
    index,
    standing,
    now,
    onselect,
  }: {
    event: AgendaEvent;
    /** Its turn as the blocks of a view grow in. */
    index: number;
    /** Where it stands in today; nothing for a class on another day. */
    standing?: Standing;
    now: number;
    onselect: (event: AgendaEvent) => void;
  } = $props();

  const words = $derived.by(() => {
    if (!standing) return "";
    if (standing === "done") return t("Done");
    return standing === "now"
      ? t("Ends {value1}", { value1: relativeTime(endTimestamp(event), now) })
      : t("Starts {value1}", {
          value1: relativeTime(eventTimestamp(event), now),
        });
  });
</script>

<button
  type="button"
  class={["class grow-y", standing]}
  style:--i={index}
  onclick={() => onselect(event)}
>
  <span class="text">
    <span class="lead">
      <CourseTag name={courseOf(event)} />
      <span class="name">{event.title}</span>
    </span>
    <span class="facts">
      {#if event.location}
        <span><span class="plate small">{event.location}</span></span>
      {/if}
      <span class="hours num">{timeRange(event)}</span>
    </span>
    {#if words}
      <span class="state num"
        >{#if standing === "done"}<Icon
            name="check"
            size={16}
          />{/if}{words}</span
      >
    {/if}
  </span>
</button>

<style>
  .class {
    --lit: color-mix(in oklab, var(--fg) 8%, var(--surface));
    display: block;
    width: 100%;
    height: 100%;
    padding: 0;
    overflow: hidden;
    container-type: size;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: color-mix(in oklab, var(--fg) 4%, var(--surface));
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .class:focus-visible {
    outline-offset: 1px;
  }
  .class:is(.now, .next) {
    --lit: color-mix(in oklab, var(--accent) 8%, var(--accent-soft));
    border-color: color-mix(in oklab, var(--accent) 45%, var(--accent-soft));
    background: var(--accent-soft);
  }
  .class:active {
    background: var(--lit);
  }
  /* A finger leaves no hover behind on the class it pressed. */
  @media (hover: hover) {
    .class:hover {
      background: var(--lit);
    }
  }
  .text {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-content: start;
    gap: 0 var(--space-3);
    height: calc(100% - var(--space-6));
    margin: var(--space-3);
  }
  .lead {
    display: flex;
    gap: var(--space-3);
  }
  .name {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1.75rem;
  }
  /* The calendar tells the hours too, so they give way to a long room: on a
     line of their own they have no height, and nothing of them shows. */
  .facts {
    grid-area: 2 / 1 / auto / -1;
    min-height: 1lh;
    margin-inline-start: var(--keyline);
    overflow: clip;
    color: var(--fg-muted);
    font-size: var(--text-sm);
    line-height: 1.75rem;
  }
  .hours {
    height: 0;
  }
  .state {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    height: 1.75rem;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  :is(.now, .next) .state {
    color: var(--accent-ink);
    font-weight: 500;
  }
  /* Finished classes step back in ink, as in the lists. */
  .done :is(.name, .plate) {
    color: var(--fg-muted);
  }
  /* On a phone the lines stand under each other: the name, the room, how
     long there is to go. A line the block has no height for moves to a second
     column, out of sight, so none is ever cut in half. */
  @container (max-width: 30rem) {
    .text {
      display: flex;
      flex-flow: column wrap;
      align-content: start;
      height: calc(100% - var(--space-4));
      margin-block: var(--space-2);
    }
    .lead {
      width: 100%;
    }
    .facts,
    .state {
      width: calc(100% - var(--keyline));
      margin-inline-start: var(--keyline);
    }
  }
  /* How many lines a name may take follows the height of the block at the
     reader's own text size: a third where all the rest still fits under it,
     and one where the room would have no place under two. */
  @container (min-width: 15.01rem) and (min-height: 6.5lh) {
    .name {
      -webkit-line-clamp: 3;
      line-clamp: 3;
    }
  }
  @container (max-height: 4.2lh) {
    .name {
      -webkit-line-clamp: 1;
      line-clamp: 1;
    }
  }
  /* Two classes at once: the name goes under its tag. */
  @container (max-width: 15rem) {
    .text {
      margin-inline: var(--space-2);
    }
    .lead {
      display: grid;
      gap: var(--space-1) var(--space-2);
      justify-items: start;
    }
    .name {
      font-size: var(--text-sm);
      line-height: 1.25rem;
    }
    .facts,
    .state {
      width: 100%;
      margin: 0;
    }
    .facts {
      line-height: 1.5rem;
    }
    /* How long there is to go may take two lines here. */
    .state {
      height: auto;
      min-height: 1.75rem;
      line-height: 1.25rem;
      text-wrap: balance;
    }
  }
  /* The tag takes a line of its own there. */
  @container (max-width: 15rem) and (max-height: 4.9lh) {
    .name {
      -webkit-line-clamp: 1;
      line-clamp: 1;
    }
  }
  /* A class of an hour or less has no space above and below to give, keeps
     its name beside the tag, and says it all on one line where that is wide
     enough. */
  @container (max-height: 4.5rem) {
    .text {
      justify-content: center;
      height: 100%;
      margin-block: 0;
    }
    .lead {
      display: flex;
      align-items: center;
    }
  }
  /* In a narrow one the letters are smaller, and two lines of them still fit
     beside the tag. */
  @container (max-width: 15rem) and (min-height: 1.75lh) and (max-height: 4.5rem) {
    .name {
      -webkit-line-clamp: 2;
      line-clamp: 2;
    }
  }
  @container (max-height: 4.5rem) and (min-width: 30rem) {
    .text {
      grid-template-columns: fit-content(60%) minmax(9ch, 1fr) auto;
      align-content: center;
    }
    .lead {
      grid-area: 1 / 1;
      min-width: 0;
    }
    .facts {
      grid-area: 1 / 2;
      margin: 0;
    }
    .state {
      grid-area: 1 / 3;
      white-space: nowrap;
    }
  }
</style>
