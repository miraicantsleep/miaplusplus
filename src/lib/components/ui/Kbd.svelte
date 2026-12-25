<script lang="ts">
  /** Renders a key combination such as ["Ctrl", "K"] or ["G", "T"]. */
  let {
    keys,
    tone = "default",
  }: { keys: string[]; tone?: "default" | "inverse" } = $props();
</script>

<span class="kbd" class:inverse={tone === "inverse"}>
  {#each keys as key, index (index)}<kbd>{key}</kbd>{/each}
</span>

<style>
  .kbd {
    display: inline-flex;
    align-items: center;
    gap: 0.1875rem;
  }
  kbd {
    display: inline-grid;
    place-items: center;
    min-width: 1.375rem;
    height: 1.375rem;
    padding-inline: 0.3125rem;
    border: 1px solid var(--line-strong);
    border-bottom-width: 1.5px;
    border-radius: var(--radius-xs);
    background: var(--surface);
    color: var(--fg-muted);
    font: 500 var(--text-3xs) / 1 var(--font-mono);
    text-transform: none;
  }
  /* Phones and tablets have no keyboard to press these on. */
  @media (hover: none) and (pointer: coarse) {
    .kbd {
      display: none;
    }
  }
  .inverse kbd {
    background: transparent;
    border-color: color-mix(in oklab, var(--primary-on) 35%, transparent);
    color: color-mix(in oklab, var(--primary-on) 80%, transparent);
  }
</style>
