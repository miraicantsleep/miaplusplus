<script lang="ts">
  /** Hide the wordmark visually when the sidebar collapses. */
  let { compact = false }: { compact?: boolean } = $props();
</script>

<span class="brand" class:compact>
  <img src="/favicon.png?v=2" width="28" height="28" alt="" />
  <span class="name" class:sr-only={compact}>MIA++</span>
</span>

<style>
  .brand {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2-5);
    color: var(--fg);
    white-space: nowrap;
  }
  img {
    width: 1.75rem;
    height: 1.75rem;
    flex: none;
  }
  .name {
    font: 600 var(--text-md) / 1 var(--font-sans);
    letter-spacing: -0.02em;
  }
</style>
