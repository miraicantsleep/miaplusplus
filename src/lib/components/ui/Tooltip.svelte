<script lang="ts">
  import { Tooltip } from "bits-ui";
  import type { Snippet } from "svelte";
  import Kbd from "./Kbd.svelte";

  let {
    label,
    keys,
    side = "bottom",
    disabled = false,
    trigger,
  }: {
    label: string;
    keys?: string[];
    side?: "top" | "right" | "bottom" | "left";
    disabled?: boolean;
    trigger: Snippet<[Record<string, unknown>]>;
  } = $props();
</script>

<Tooltip.Root delayDuration={350} {disabled}>
  <Tooltip.Trigger>
    {#snippet child({ props })}{@render trigger(props)}{/snippet}
  </Tooltip.Trigger>
  <Tooltip.Portal>
    <!-- Escape closes the dialog it is in, and the tooltip along with it. -->
    <Tooltip.Content
      class="ui-tooltip"
      {side}
      sideOffset={6}
      escapeKeydownBehavior="defer-otherwise-close"
    >
      <span>{label}</span>
      {#if keys}<Kbd {keys} tone="inverse" />{/if}
    </Tooltip.Content>
  </Tooltip.Portal>
</Tooltip.Root>
