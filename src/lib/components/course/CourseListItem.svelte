<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "../ui/Icon.svelte";
  import CourseTag from "./CourseTag.svelte";

  /**
   * One course in a master list (Presensi, Materials). Beside a detail
   * pane it marks the current course; alone on a phone it opens in place,
   * so `expanded` is set and the caret turns down.
   */
  let {
    name,
    title,
    active = false,
    expanded,
    muted = false,
    onclick,
    lead,
    sub,
    trail,
  }: {
    /** The course's full name, for its line tag. */
    name?: string;
    title: string;
    active?: boolean;
    /** Set when the course opens in place instead of in a pane. */
    expanded?: boolean;
    /** Nothing to open yet: the name steps back. */
    muted?: boolean;
    onclick: () => void;
    /** Replaces the course tag, as "Latest" does with a clock. */
    lead?: Snippet;
    sub?: Snippet;
    trail?: Snippet;
  } = $props();
</script>

<button
  type="button"
  class="course-item"
  class:active
  class:muted
  aria-expanded={expanded}
  aria-current={expanded === undefined && active ? "true" : undefined}
  {onclick}
>
  {#if lead}{@render lead()}{:else if name}<CourseTag {name} />{/if}
  <span class="names">
    <span class="name">{title}</span>
    {#if sub}<span class="sub">{@render sub()}</span>{/if}
  </span>
  {@render trail?.()}
  <Icon
    name={expanded === undefined ? "caret-right" : "caret-down"}
    size={14}
    class={expanded === undefined ? "chev nudge" : "chev"}
  />
</button>

<style>
  .course-item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: 3.25rem;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .course-item:hover {
    background: var(--hover);
  }
  .course-item.active {
    background: var(--active);
  }
  .names {
    display: grid;
    gap: var(--space-1);
    flex: 1;
    min-width: 0;
  }
  /* Long names wrap to a second line rather than lose their end: the
     name is how a student finds the course. */
  .name {
    display: -webkit-box;
    overflow: hidden;
    font-size: var(--text-sm);
    font-weight: 500;
    line-height: 1.35;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .muted .name {
    color: var(--fg-muted);
    font-weight: 400;
  }
  .sub {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-0-5) var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  /* A sub snippet with nothing to say must not leave a blank line that
     lifts the name above the tag and trail. */
  .sub:empty {
    display: none;
  }
  .course-item :global(.chev) {
    flex: none;
    color: var(--fg-muted);
    transition:
      rotate var(--dur-2) var(--ease-out),
      transform var(--dur-2) var(--ease-out);
  }
  .course-item[aria-expanded="true"] :global(.chev) {
    rotate: 180deg;
  }
  @media (forced-colors: active) {
    .course-item.active {
      outline: 2px solid Highlight;
      outline-offset: -2px;
    }
  }
</style>
