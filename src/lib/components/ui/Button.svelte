<script lang="ts">
  import type { Snippet } from "svelte";
  import type {
    HTMLAnchorAttributes,
    HTMLButtonAttributes,
  } from "svelte/elements";
  import Icon, { type IconName } from "./Icon.svelte";
  import Spinner from "./Spinner.svelte";

  type Props = {
    variant?: "primary" | "secondary" | "ghost" | "danger";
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

  const iconSize = $derived(size === "lg" ? 20 : size === "sm" ? 16 : 18);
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
    class={["btn tap", variant, size, className]}
    {...rest as HTMLAnchorAttributes}>{@render content()}</a
  >
{:else}
  <button
    bind:this={ref}
    {type}
    class={["btn tap", variant, size, className]}
    disabled={disabled || loading}
    aria-busy={loading || undefined}
    {...rest as HTMLButtonAttributes}>{@render content()}</button
  >
{/if}

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    flex: none;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: var(--face);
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
    background: var(--lit);
    transform: scale(calc(1 - 0.02 * var(--move)));
  }
  /* A finger leaves no hover behind on the button it pressed. */
  @media (hover: hover) {
    .btn:hover:not(:disabled) {
      background: var(--lit);
    }
    .ghost:hover:not(:disabled) {
      color: var(--fg);
    }
  }
  .btn:disabled {
    opacity: 0.5;
  }
  .sm {
    height: var(--control-sm);
    padding-inline: var(--space-2-5);
    font-size: var(--text-xs);
  }
  .md {
    height: var(--control-md);
    padding-inline: var(--space-3);
  }
  .lg {
    height: var(--control-lg);
    padding-inline: var(--space-5);
    font-size: var(--text-base);
    border-radius: var(--radius-md);
  }
  /* Each kind: its face, and that while it is pointed at or pressed. */
  .primary {
    --face: var(--primary);
    --lit: var(--primary-hover);
    color: var(--primary-on);
    box-shadow: var(--shadow-xs);
  }
  .secondary {
    --face: var(--surface);
    --lit: var(--hover);
    border-color: var(--line-strong);
    color: var(--fg);
    box-shadow: var(--shadow-xs);
  }
  .ghost {
    --face: transparent;
    --lit: var(--hover);
    color: var(--fg-muted);
  }
  .danger {
    --face: var(--danger);
    --lit: color-mix(in oklab, var(--danger) 94%, white);
    color: var(--danger-on);
  }
  .label {
    display: inline-flex;
    align-items: center;
  }
  .btn :global(.trail) {
    margin-inline-end: calc(var(--space-1) * -1);
    opacity: 0.8;
  }
  @media (forced-colors: active) {
    .btn {
      border-color: ButtonText;
    }
    /* The tokens are the reader's own colours then. Without this, a plate
       behind the label hides it on a filled button. */
    :is(.primary, .danger) {
      forced-color-adjust: none;
    }
  }
</style>
