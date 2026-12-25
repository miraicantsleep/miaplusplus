<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import type { MaterialRow } from "./materials";
  import { materialHref } from "./open.svelte";

  /**
   * The versions a page comes in, such as one for each group of a lab, to
   * pick your own from. When there are more than fit, the row scrolls.
   */
  let {
    set,
    current,
    courseId,
  }: {
    set: Extract<MaterialRow, { kind: "set" }>;
    /** The id of the version being read. */
    current: number;
    courseId: number;
  } = $props();

  let placed = false;
  /** Keeps the chosen one in sight, with its neighbours either side. */
  function centre(chip: HTMLElement) {
    const row = chip.parentElement!;
    row.scrollTo({
      left: chip.offsetLeft - (row.clientWidth - chip.offsetWidth) / 2,
      behavior: placed && !prefersReducedMotion.current ? "smooth" : "instant",
    });
    placed = true;
  }

  /** A mouse wheel only turns one way, so over the row it moves the row for
   *  as long as there is more of it, and the page after that. */
  function onwheel(event: WheelEvent & { currentTarget: HTMLElement }) {
    if (event.deltaX || event.ctrlKey) return;
    const row = event.currentTarget;
    const before = row.scrollLeft;
    row.scrollLeft += event.deltaY;
    if (row.scrollLeft !== before) event.preventDefault();
  }
</script>

<nav
  class="variants"
  aria-label={set.name}
  data-sveltekit-replacestate
  data-sveltekit-keepfocus
>
  {#if set.label}<span class="label">{set.label}</span>{/if}
  <div class="chips" {onwheel}>
    {#each set.variants as { text, material } (material.id)}
      {@const chosen = material.id === current}
      <a
        class="chip tap num"
        href={materialHref(material, courseId)}
        aria-current={chosen ? "page" : undefined}
        aria-label={set.label ? `${set.label} ${text}` : undefined}
        {@attach chosen && centre}>{text}</a
      >
    {/each}
  </div>
</nav>

<style>
  .variants {
    display: flex;
    flex: 1;
    align-items: center;
    min-width: 0;
  }
  .label {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* The row reaches a little past the page's column and fades at its ends,
     so a chip that is cut off shows there are more. */
  .chips {
    --start: var(--space-4);
    position: relative;
    display: flex;
    flex: 1;
    gap: var(--space-2);
    min-width: 0;
    margin: calc(var(--space-1) * -1) calc(var(--space-4) * -1);
    margin-inline-start: calc(var(--start) * -1);
    padding: var(--space-1) var(--space-4);
    padding-inline-start: var(--start);
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scroll-padding-inline: var(--space-4);
    scrollbar-width: none;
    mask-image: linear-gradient(
      to right,
      transparent,
      black var(--start),
      black calc(100% - var(--space-4)),
      transparent
    );
  }
  /* A chip that passes under the label's edge keeps clear of the word. */
  .label + .chips {
    --start: var(--space-2);
    margin-inline-start: var(--space-2);
  }
  .chip {
    display: inline-grid;
    flex: none;
    place-items: center;
    min-width: 3.5rem;
    height: var(--control-md);
    padding-inline: var(--space-4);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    font-size: var(--text-sm);
    font-weight: 500;
    transition:
      background-color var(--dur-1) var(--ease-out),
      border-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .chip:hover {
    background: var(--hover);
  }
  .chip[aria-current] {
    border-color: var(--primary);
    background: var(--primary);
    color: var(--primary-on);
  }
  @media (forced-colors: active) {
    .chip[aria-current] {
      forced-color-adjust: none;
      border-color: Highlight;
      background: Highlight;
      color: HighlightText;
    }
  }
</style>
