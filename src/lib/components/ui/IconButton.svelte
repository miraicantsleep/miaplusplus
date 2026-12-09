<script lang="ts">
  import { mergeProps } from "bits-ui";
  import type {
    HTMLAnchorAttributes,
    HTMLButtonAttributes,
  } from "svelte/elements";
  import Icon, { type IconName, type IconWeight } from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    icon,
    label,
    keys,
    size = "md",
    weight = "regular",
    tooltipSide = "bottom",
    href,
    class: className,
    ...rest
  }: {
    icon: IconName;
    /** Accessible name; also shown as the tooltip. */
    label: string;
    keys?: string[];
    size?: "sm" | "md" | "lg";
    weight?: IconWeight;
    tooltipSide?: "top" | "right" | "bottom" | "left";
    href?: string;
    class?: string;
  } & Omit<HTMLButtonAttributes, "class"> &
    Omit<HTMLAnchorAttributes, "class"> = $props();

  const iconSize = $derived(size === "lg" ? 20 : size === "sm" ? 14 : 16);
</script>

<Tooltip {label} {keys} side={tooltipSide}>
  {#snippet trigger(props)}
    {#if href}
      <a
        {...mergeProps(props, rest) as HTMLAnchorAttributes}
        {href}
        class={["icon-btn", size, className]}
        aria-label={label}
      >
        <Icon name={icon} size={iconSize} {weight} />
      </a>
    {:else}
      <button
        {...mergeProps(props, rest) as HTMLButtonAttributes}
        type="button"
        class={["icon-btn", size, className]}
        aria-label={label}
      >
        <Icon name={icon} size={iconSize} {weight} />
      </button>
    {/if}
  {/snippet}
</Tooltip>

<style>
  .icon-btn {
    display: inline-grid;
    place-items: center;
    flex: none;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out),
      transform var(--dur-1) var(--ease-out);
  }
  .icon-btn:active:not(:disabled) {
    transform: scale(calc(1 - 0.04 * var(--move)));
  }
  /* An open menu keeps its trigger lit. Not data-state="open": a dialog's
     close button carries that while its dialog is open, and would look
     pressed the whole time. */
  .icon-btn:hover:not(:disabled),
  .icon-btn[aria-expanded="true"] {
    background: var(--hover);
    color: var(--fg);
  }
  .icon-btn:disabled {
    opacity: 0.45;
  }
  .sm {
    width: 1.5rem;
    height: 1.5rem;
  }
  .md {
    width: 2rem;
    height: 2rem;
  }
  .lg {
    width: 2.5rem;
    height: 2.5rem;
  }
  @media (pointer: coarse) {
    .sm,
    .md {
      width: var(--target-touch);
      height: var(--target-touch);
    }
  }
</style>
