<script lang="ts">
  import type { Snippet } from "svelte";
  import type {
    HTMLAnchorAttributes,
    HTMLButtonAttributes,
  } from "svelte/elements";
  import Icon, { type IconName } from "./Icon.svelte";
  import Spinner from "./Spinner.svelte";

  type Props = {
    variant?: "primary" | "secondary" | "ghost" | "danger" | "accent";
    size?: "sm" | "md" | "lg";
    icon?: IconName;
    iconRight?: IconName;
    loading?: boolean;
    href?: string;
    children?: Snippet;
    class?: string;
    ref?: HTMLElement | null;
  } & Omit<HTMLButtonAttributes, "class"> &
    Omit<HTMLAnchorAttributes, "class">;

  let {
    variant = "secondary",
    size = "md",
    icon,
    iconRight,
    loading = false,
    href,
    children,
    class: className,
    disabled,
    type = "button",
    ref = $bindable(null),
    ...rest
  }: Props = $props();

  const iconSize = $derived(size === "lg" ? 18 : 16);
</script>

{#snippet content()}
  {#if loading}
    <Spinner size={iconSize} />
  {:else if icon}
    <Icon name={icon} size={iconSize} />
  {/if}
  {#if children}<span class="label">{@render children()}</span>{/if}
  {#if iconRight}<Icon name={iconRight} size={iconSize} class="trail" />{/if}
{/snippet}

{#if href && !disabled}
  <a
    bind:this={ref}
    {href}
    class={["btn", variant, size, className]}
    {...rest as HTMLAnchorAttributes}>{@render content()}</a
  >
{:else}
  <button
    bind:this={ref}
    {type}
    class={["btn", variant, size, className]}
    disabled={disabled || loading}
    aria-busy={loading || undefined}
    {...rest as HTMLButtonAttributes}>{@render content()}</button
  >
{/if}

<style>
  .btn {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1-5);
    flex: none;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    font: 500 var(--text-sm) / 1 var(--font-sans);
    white-space: nowrap;
    user-select: none;
    text-decoration: none;
    transition:
      background-color var(--dur-1) var(--ease-out),
      border-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out),
      transform var(--dur-1) var(--ease-out);
  }
  .btn:active:not(:disabled) {
    transform: scale(calc(1 - 0.02 * var(--move)));
  }
  .btn:disabled {
    opacity: 0.5;
  }
  .sm {
    height: 1.75rem;
    padding-inline: var(--space-2);
    font-size: var(--text-xs);
  }
  .md {
    height: 2rem;
    padding-inline: var(--space-3);
  }
  .lg {
    height: 2.5rem;
    padding-inline: var(--space-4);
    font-size: var(--text-base);
    border-radius: var(--radius-md);
  }
  .primary {
    background: var(--primary);
    color: var(--primary-on);
    box-shadow: var(--shadow-xs);
  }
  .primary:hover:not(:disabled) {
    background: var(--primary-hover);
  }
  .accent {
    background: var(--accent);
    color: var(--accent-on);
    box-shadow: var(--shadow-xs);
  }
  .accent:hover:not(:disabled) {
    filter: brightness(1.06);
  }
  .secondary {
    background: var(--surface);
    border-color: var(--line-strong);
    color: var(--fg);
    box-shadow: var(--shadow-xs);
  }
  .secondary:hover:not(:disabled) {
    background: var(--hover);
  }
  .ghost {
    background: transparent;
    color: var(--fg-muted);
  }
  .ghost:hover:not(:disabled) {
    background: var(--hover);
    color: var(--fg);
  }
  .danger {
    background: var(--danger);
    color: var(--danger-on);
  }
  .danger:hover:not(:disabled) {
    filter: brightness(1.06);
  }
  .label {
    display: inline-flex;
    align-items: center;
  }
  .btn :global(.trail) {
    margin-inline-end: calc(var(--space-1) * -1);
    opacity: 0.8;
  }
  @media (pointer: coarse) {
    .sm,
    .md {
      min-height: var(--target-touch);
    }
  }
  @media (forced-colors: active) {
    .btn {
      border-color: ButtonText;
    }
  }
</style>
