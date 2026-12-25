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
  }: {
    icon: IconName;
    title: string;
    children?: Snippet;
    action?: Snippet;
    compact?: boolean;
  } = $props();
</script>

<div class="empty" class:compact>
  <span class="art"
    ><Icon name={icon} weight="duotone" size={compact ? 32 : 44} /></span
  >
  <h2 class="title">{title}</h2>
  {#if children}<p class="text">{@render children()}</p>{/if}
  {#if action}<div class="action">{@render action()}</div>{/if}
</div>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: var(--space-1-5);
    padding: var(--space-16) var(--space-5);
    text-align: center;
  }
  .compact {
    padding: var(--space-10) var(--space-4);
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
    font-size: var(--text-md);
    font-weight: 600;
  }
  /* Centred lines read best evened out, with no word stranded below. */
  .text {
    max-width: 42ch;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-base);
    text-wrap: balance;
  }
  .action {
    margin-top: var(--space-4);
  }
</style>
