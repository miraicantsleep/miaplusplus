<script lang="ts">
  import type { Snippet } from "svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import type { Standing } from "../display-format.svelte";

  /**
   * A row led by its time: when, which course, what, where, and what stands
   * out about it. Every list of classes, deadlines or exams is made of these,
   * so their columns line up down a page.
   */
  let {
    start,
    end,
    flag = false,
    course,
    title,
    room,
    standing,
    struck = false,
    elapsed,
    sub,
    state,
    href,
    onclick,
  }: {
    /** The large line of the time column, and the small one under it. */
    start: string;
    end?: string;
    /** A deadline: its flag stands where a class says when it ends. */
    flag?: boolean;
    course: string;
    title: string;
    room?: string;
    standing?: Standing;
    /** Handed in. */
    struck?: boolean;
    /** How much of what is on now is behind, from 0 to 1. */
    elapsed?: number;
    sub?: Snippet;
    state?: Snippet;
    /** A page outside the app; without it or a press, the row only tells. */
    href?: string;
    onclick?: (event: MouseEvent) => void;
  } = $props();
  const look = $derived(["row", standing]);
</script>

{#snippet body()}
  <span class="time num">
    <span class="start">{start}</span>
    {#if flag}
      <span class="end flag">
        <Icon name="flag" weight="fill" size={16} />
        <span class="sr-only">{t("Due")}</span>
      </span>
    {:else if end}
      <span class="end">{end}</span>
    {/if}
  </span>
  <span class="course"><CourseTag name={course} /></span>
  <span class="row-main">
    <span class={["row-title", { struck }]}>{title}</span>
    {@render sub?.()}
  </span>
  <!-- Two columns of a wide board; the line under the name in a narrow
       one. -->
  <span class="about facts">
    {#if state}<span class="state num">{@render state()}</span>{/if}
    {#if room}
      <span class="room"><span class="plate">{room}</span></span>
    {/if}
  </span>
  {#if elapsed !== undefined}
    <span class="elapsed" style:transform="scaleX({elapsed})" aria-hidden="true"
    ></span>
  {/if}
{/snippet}

{#if href}
  <a class={look} {href} target="_blank" rel="noopener noreferrer" {onclick}>
    {@render body()}
  </a>
{:else if onclick}
  <button type="button" class={look} {onclick}>{@render body()}</button>
{:else}
  <div class={look}>{@render body()}</div>
{/if}

<style>
  /* Large letters make the times wider, and their column with them. */
  .row {
    --when: minmax(calc(var(--keyline) - var(--space-3)), max-content);
    display: grid;
    overflow: clip;
  }
  .time,
  .course,
  .room,
  .state {
    display: grid;
    align-content: center;
    min-height: var(--row-text);
  }
  .time {
    grid-area: time;
    gap: var(--space-0-5);
  }
  .start {
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.01em;
  }
  .end {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .flag {
    display: flex;
    align-items: center;
    height: 1.5em;
  }
  .course {
    grid-area: course;
  }
  .row-main {
    grid-area: main;
  }
  .now,
  .next {
    background: var(--accent-soft);
  }
  :is(a, button):is(.now, .next):active {
    background: color-mix(in oklch, var(--accent-soft) 80%, var(--hover));
  }
  @media (hover: hover) {
    :is(a, button):is(.now, .next):hover {
      background: color-mix(in oklch, var(--accent-soft) 80%, var(--hover));
    }
  }
  /* How much of the class is behind, along the bottom of its row. */
  .elapsed {
    position: absolute;
    inset: auto 0 0;
    height: 3px;
    background: var(--accent);
    transform-origin: left;
    transition: transform 600ms var(--ease-out);
  }
  /* Finished rows step back in ink, not opacity, so they stay readable. */
  .done :is(.start, .row-title, .plate) {
    color: var(--fg-muted);
  }
  @container rows (min-width: 42rem) {
    .row {
      grid-template-columns:
        var(--when) auto minmax(0, 1fr) var(--room-column)
        var(--state-column);
      grid-template-areas: "time course main room state";
    }
    .about {
      display: contents;
    }
    .about > * {
      margin: 0;
      padding: 0;
    }
    .about > ::before {
      content: none;
    }
    .state {
      grid-area: state;
      justify-items: end;
      gap: var(--space-1);
    }
    .room {
      grid-area: room;
      justify-items: start;
      max-width: 14rem;
    }
  }
  /* Two lines a row: the name, then what stands out about it and where. */
  @container rows (max-width: 41.99rem) {
    .row {
      --row-text: 0;
      grid-template-columns: var(--when) auto minmax(0, 1fr);
      grid-template-areas: "time course main" "time course about";
      row-gap: var(--space-1);
    }
    .start {
      font-size: var(--text-base);
      line-height: 1.4;
    }
    .course {
      align-content: center;
    }
    .about {
      grid-area: about;
      align-items: center;
      row-gap: var(--space-1);
      font-size: var(--text-sm);
    }
    .state,
    .room {
      display: flex;
      align-items: center;
    }
    /* The time left takes a line of its own when a badge leaves it no room.
       What stands out comes first on its line, so it needs no dot. */
    .state {
      flex-wrap: wrap;
      gap: var(--space-1) var(--space-2);
    }
    .state::before {
      content: none;
    }
    .plate {
      min-height: 1.5rem;
      padding-inline: var(--space-1-5);
      font-size: var(--text-2xs);
    }
  }
  @media (forced-colors: active) {
    .now,
    .next {
      outline: 2px solid Highlight;
      outline-offset: -2px;
    }
  }
</style>
