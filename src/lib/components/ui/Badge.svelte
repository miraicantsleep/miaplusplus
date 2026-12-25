<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon, { type IconName } from "./Icon.svelte";

  let {
    tone = "neutral",
    size = "md",
    icon,
    children,
  }: {
    tone?: "neutral" | "accent" | "danger" | "warning" | "success";
    size?: "sm" | "md";
    icon?: IconName;
    children: Snippet;
  } = $props();
</script>

<span class={["badge", tone, size]}>
  {#if icon}<Icon name={icon} size={size === "sm" ? 14 : 16} />{/if}
  {@render children()}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    height: 1.75rem;
    padding-inline: var(--space-2);
    border-radius: var(--radius-xs);
    font: 500 var(--text-xs) / 1 var(--font-sans);
    white-space: nowrap;
  }
  .badge.sm {
    gap: 0.3125rem;
    height: 1.5rem;
    padding-inline: var(--space-1-5);
    font-size: var(--text-2xs);
  }
  .neutral {
    background: var(--hover);
    color: var(--fg-muted);
  }
  .accent {
    background: var(--accent-soft);
    color: var(--accent-ink);
  }
  .danger {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .warning {
    background: var(--warning-soft);
    color: var(--warning);
  }
  .success {
    background: var(--success-soft);
    color: var(--success);
  }
  @media (forced-colors: active) {
    .badge {
      border: 1px solid CanvasText;
    }
  }
</style>
