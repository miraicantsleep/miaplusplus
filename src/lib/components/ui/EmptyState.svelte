<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon, { type IconName } from "./Icon.svelte";

  /** Says what is empty, why, and what to do next. */
  let {
    icon,
    title,
    children,
    action,
    compact = false,
    level = 2,
  }: {
    icon: IconName;
    title: string;
    children?: Snippet;
    action?: Snippet;
    compact?: boolean;
    /** Heading level of the title, one below the section it sits in. */
    level?: 2 | 3 | 4;
  } = $props();
</script>

<div class="empty" class:compact>
  <span class="art"
    ><Icon name={icon} weight="duotone" size={compact ? 24 : 32} /></span
  >
  <svelte:element this={`h${level}`} class="title">{title}</svelte:element>
  {#if children}<p class="text">{@render children()}</p>{/if}
  {#if action}<div class="action">{@render action()}</div>{/if}
</div>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: var(--space-1);
    padding: var(--space-10) var(--space-5);
    text-align: center;
  }
  .compact {
    padding: var(--space-6) var(--space-4);
  }
  .art {
    animation: drop-in 420ms var(--ease-out) both;
    display: grid;
    place-items: center;
    margin-bottom: var(--space-2);
    color: var(--fg-muted);
  }
  .title {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: 600;
  }
  /* Centred lines read best evened out, with no word stranded below. */
  .text {
    max-width: 38ch;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
    text-wrap: balance;
  }
  .action {
    margin-top: var(--space-3);
  }
</style>
