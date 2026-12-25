<script lang="ts">
  import { mergeProps } from "bits-ui";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import Icon, { type IconName, type IconWeight } from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    icon,
    label,
    keys,
    size = "md",
    weight = "regular",
    tooltipSide = "bottom",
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
    class?: string;
  } & Omit<HTMLButtonAttributes, "class"> = $props();

  const iconSize = $derived(size === "lg" ? 24 : size === "sm" ? 18 : 20);
</script>

<Tooltip {label} {keys} side={tooltipSide}>
  {#snippet trigger(props)}
    <button
      {...mergeProps(props, rest) as HTMLButtonAttributes}
      type="button"
      class={["icon-btn tap", size, className]}
      aria-label={label}
    >
      <Icon name={icon} size={iconSize} {weight} />
    </button>
  {/snippet}
</Tooltip>

<style>
  .sm {
    --size: var(--control-sm);
  }
  .lg {
    --size: var(--control-lg);
  }
</style>
