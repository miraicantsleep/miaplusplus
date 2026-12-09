<script lang="ts">
  import type { Snippet } from "svelte";

  /**
   * The page's title row: a modest title, its context, and the actions that
   * act on the whole page. Sticky so actions stay in reach while scrolling.
   */
  let {
    title,
    context,
    actions,
    toolbar,
  }: {
    title: string;
    context?: Snippet;
    actions?: Snippet;
    /** A second row for view controls, still inside the sticky header. */
    toolbar?: Snippet;
  } = $props();
</script>

<svelte:head><title>{title} · MIA++</title></svelte:head>

<header class="page-header">
  <div class="row">
    <div class="heading">
      <h1 id="page-title" tabindex="-1">{title}</h1>
      {#if context}<p class="context">{@render context()}</p>{/if}
    </div>
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
  </div>
  {#if toolbar}<div class="toolbar">{@render toolbar()}</div>{/if}
</header>

<style>
  .page-header {
    position: sticky;
    top: 0;
    z-index: 20;
    padding-inline: var(--page-gutter);
    border-bottom: 1px solid var(--line);
    background: color-mix(
      in oklch,
      var(--bg) var(--bar-fill, 92%),
      transparent
    );
    -webkit-backdrop-filter: var(--bar-blur);
    backdrop-filter: var(--bar-blur);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--header-height);
  }
  .heading {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 var(--space-3);
    min-width: 0;
  }
  /* The page's name is set in the display serif; its context stays in Geist. */
  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-lg);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.01em;
    white-space: nowrap;
  }
  h1:focus {
    outline: none;
  }
  .context {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* A context with nothing to say takes no line and no gap. */
  .context:empty {
    display: none;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex: none;
  }
  .toolbar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-bottom: var(--space-2);
  }
  @media (max-width: 47.99rem) {
    .page-header {
      position: static;
      background: transparent;
      -webkit-backdrop-filter: none;
      backdrop-filter: none;
      border-bottom: 0;
    }
    .row {
      flex-wrap: wrap;
      align-items: flex-start;
      row-gap: var(--space-2);
      padding-top: var(--space-4);
      min-height: 0;
    }
    .heading {
      display: grid;
      gap: var(--space-0-5);
    }
    /* As tall as the title's first line, so the actions centre on it
       rather than hugging the top of the title block. */
    .actions {
      flex-wrap: wrap;
      min-height: calc(var(--text-xl) * 1.2);
    }
    h1 {
      font-size: var(--text-xl);
      white-space: normal;
    }
    .context {
      flex-direction: column;
      align-items: flex-start;
    }
    .context :global(.sep) {
      display: none;
    }
    /* Controls sit clear of the title block, not against it. */
    .toolbar {
      padding-top: var(--space-3);
    }
  }
</style>
