<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon, { type IconName } from "./Icon.svelte";

  let {
    tone = "neutral",
    size = "md",
    icon,
    dot = false,
    children,
  }: {
    tone?: "neutral" | "accent" | "danger" | "warning" | "success";
    size?: "sm" | "md";
    icon?: IconName;
    /** A leading status dot instead of an icon. */
    dot?: boolean;
    children: Snippet;
  } = $props();
</script>

<span class={["badge", tone, size]}>
  {#if dot}<span class="dot" aria-hidden="true"></span>{:else if icon}<Icon
      name={icon}
      size={size === "sm" ? 11 : 12}
    />{/if}
  {@render children()}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 0.3125rem;
    height: 1.25rem;
    padding-inline: 0.4375rem;
    border-radius: var(--radius-xs);
    font: 500 var(--text-xs) / 1 var(--font-sans);
    white-space: nowrap;
  }
  .badge.sm {
    gap: 0.25rem;
    height: 1.125rem;
    padding-inline: 0.375rem;
    font-size: var(--text-2xs);
  }
  .badge.sm .dot {
    width: 0.3125rem;
    height: 0.3125rem;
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
  .dot {
    width: 0.375rem;
    height: 0.375rem;
    border-radius: 50%;
    background: currentColor;
  }
  @media (forced-colors: active) {
    .badge {
      border: 1px solid CanvasText;
    }
  }
</style>
