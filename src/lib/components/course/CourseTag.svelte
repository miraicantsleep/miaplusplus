<script lang="ts">
  import { courseLine } from "./courses.svelte";

  /** The course's line bullet: its code on its colour. */
  let { name, size = "md" }: { name: string; size?: "sm" | "md" } = $props();
  const line = $derived(courseLine(name));
</script>

<span
  class={["tag course-tone", size]}
  style:--h={line.hue}
  style:--cc={line.chroma}
  title={name}
  aria-hidden="true">{line.code}</span
>

<style>
  .tag {
    display: inline-grid;
    place-items: center;
    flex: none;
    /* What stands before a name fills the column up to it. */
    min-width: calc(var(--keyline) - var(--space-3));
    height: var(--tag-md);
    padding-inline: var(--space-1-5);
    border-radius: var(--radius-xs);
    background: var(--course-solid);
    color: var(--cs-on);
    font: 600 var(--text-xs) / 1 var(--font-mono);
    letter-spacing: 0.02em;
  }
  /* Wide enough for a four-letter code (MPPL), so titles beside small tags
     share one column instead of stepping right on the longer codes. */
  .sm {
    min-width: 2.625rem;
    height: var(--tag-sm);
    padding-inline: var(--space-1);
    font-size: var(--text-3xs);
  }
  @media (max-width: 47.99rem) {
    .md {
      padding-inline: var(--space-1);
      font-size: var(--text-2xs);
    }
  }
  @media (forced-colors: active) {
    .tag {
      border: 1px solid CanvasText;
      background: Canvas;
      color: CanvasText;
    }
  }
</style>
