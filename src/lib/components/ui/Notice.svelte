<script lang="ts">
  import type { Snippet } from "svelte";
  import { prefersReducedMotion } from "svelte/motion";
  import { slide } from "svelte/transition";
  import Icon, { type IconName } from "./Icon.svelte";

  /** An inline status line: a sync problem, stale data, or a sample label. */
  let {
    tone = "warning",
    icon,
    children,
    action,
    live = false,
  }: {
    tone?: "warning" | "danger" | "neutral";
    /** Announce a neutral notice too, for one that appears in answer to
     *  something the person just did (stepping to another week, say). */
    live?: boolean;
    icon?: IconName;
    children: Snippet;
    action?: Snippet;
  } = $props();

  const glyph = $derived<IconName>(
    icon ?? (tone === "neutral" ? "info" : "warning-circle"),
  );
</script>

<div
  class={["notice", tone]}
  role={tone === "neutral" && !live ? undefined : "status"}
  transition:slide={{ duration: prefersReducedMotion.current ? 0 : 180 }}
>
  <Icon
    name={glyph}
    size={20}
    weight={tone === "neutral" ? "regular" : "fill"}
  />
  <p>{@render children()}</p>
  {#if action}<div class="action">{@render action()}</div>{/if}
</div>

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 3.25rem;
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
  }
  .notice > :global(.icon) {
    flex: none;
  }
  p {
    flex: 1;
    min-width: 0;
    margin: 0;
    padding-block: var(--space-1);
    color: var(--fg);
  }
  .warning {
    background: var(--warning-soft);
    border-color: color-mix(in oklab, var(--warning) 22%, transparent);
  }
  .warning > :global(.icon) {
    color: var(--warning);
  }
  .danger {
    background: var(--danger-soft);
    border-color: color-mix(in oklab, var(--danger) 22%, transparent);
  }
  .danger > :global(.icon) {
    color: var(--danger);
  }
  .neutral {
    background: var(--surface-2);
    border-color: var(--line);
  }
  .neutral > :global(.icon) {
    color: var(--fg-muted);
  }
  .action {
    display: flex;
    gap: var(--space-1);
  }
  /* On a phone the words keep the whole line and the button goes under. */
  @media (max-width: 30rem) {
    .notice {
      flex-wrap: wrap;
    }
    p {
      flex-basis: calc(100% - var(--space-8));
    }
    .action {
      margin-inline-start: var(--space-8);
    }
  }
  @media (forced-colors: active) {
    .notice {
      border-color: CanvasText;
    }
  }
</style>
