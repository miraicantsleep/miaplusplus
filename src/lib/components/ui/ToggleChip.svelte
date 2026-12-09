<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  /** A filter that is on or off. The check mark carries the state, not colour alone. */
  let {
    pressed = $bindable(false),
    children,
    swatch,
  }: {
    pressed?: boolean;
    children: Snippet;
    /** Optional leading marker drawn by the caller. */
    swatch?: Snippet;
  } = $props();
</script>

<button
  type="button"
  class="chip"
  aria-pressed={pressed}
  onclick={() => (pressed = !pressed)}
>
  <span class="box" aria-hidden="true">
    {#if pressed}<Icon name="check" weight="bold" size={10} />{/if}
  </span>
  {@render swatch?.()}
  {@render children()}
</button>

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    height: 1.75rem;
    padding: 0 var(--space-2) 0 var(--space-1-5);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--fg-muted);
    font: 500 var(--text-xs) / 1 var(--font-sans);
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .chip:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .chip[aria-pressed="true"] {
    color: var(--fg);
  }
  .box :global(.icon) {
    animation: check-pop 180ms var(--ease-out);
  }
  .box {
    display: grid;
    place-items: center;
    width: 0.875rem;
    height: 0.875rem;
    border: 1px solid var(--control-edge);
    border-radius: var(--radius-2xs);
    color: var(--primary-on);
    transition: background-color var(--dur-1) var(--ease-out);
  }
  [aria-pressed="true"] .box {
    border-color: var(--primary);
    background: var(--primary);
  }
  @media (pointer: coarse) {
    .chip {
      min-height: var(--target-touch);
    }
  }
  @media (forced-colors: active) {
    [aria-pressed="true"] .box {
      forced-color-adjust: none;
      border-color: Highlight;
      background: Highlight;
      color: HighlightText;
    }
  }
</style>
