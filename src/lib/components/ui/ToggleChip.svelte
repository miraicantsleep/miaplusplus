<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  /** A filter that is on or off. The check mark carries the state, not colour alone. */
  let {
    pressed = $bindable(false),
    children,
  }: {
    pressed?: boolean;
    children: Snippet;
  } = $props();
</script>

<button
  type="button"
  class="chip tap"
  aria-pressed={pressed}
  onclick={() => (pressed = !pressed)}
>
  <span class="box" aria-hidden="true">
    {#if pressed}<Icon name="check" weight="bold" size={14} />{/if}
  </span>
  {@render children()}
</button>

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: var(--control-md);
    padding: 0 var(--space-3) 0 var(--space-2-5);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--fg-muted);
    font: 500 var(--text-sm) / 1 var(--font-sans);
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .chip:is(:active, [aria-pressed="true"]) {
    color: var(--fg);
  }
  .chip:active {
    background: var(--hover);
  }
  /* A finger leaves no hover behind on the chip it pressed. */
  @media (hover: hover) {
    .chip:hover {
      background: var(--hover);
      color: var(--fg);
    }
  }
  .box :global(.icon) {
    animation: check-pop 180ms var(--ease-out);
  }
  .box {
    display: grid;
    place-items: center;
    width: 1.125rem;
    height: 1.125rem;
    border: 1px solid var(--control-edge);
    border-radius: 0.25rem;
    color: var(--primary-on);
    transition: background-color var(--dur-1) var(--ease-out);
  }
  [aria-pressed="true"] .box {
    border-color: var(--primary);
    background: var(--primary);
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
