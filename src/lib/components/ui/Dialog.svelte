<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { Dialog } from "bits-ui";
  import type { Snippet } from "svelte";
  import IconButton from "./IconButton.svelte";

  let {
    open = $bindable(false),
    title,
    description,
    width = "32rem",
    onclosed,
    children,
    footer,
  }: {
    open?: boolean;
    title: string;
    description?: string;
    width?: string;
    onclosed?: () => void;
    children?: Snippet;
    footer?: Snippet;
  } = $props();

  let content = $state<HTMLElement | null>(null);
  /** Focus the panel itself on open, so no control's tooltip pops up. */
  function focusPanel(event: Event) {
    event.preventDefault();
    content?.focus();
  }
</script>

<Dialog.Root bind:open onOpenChangeComplete={(next) => !next && onclosed?.()}>
  <Dialog.Portal>
    <Dialog.Overlay class="ui-scrim" />
    <Dialog.Content
      bind:ref={content}
      onOpenAutoFocus={focusPanel}
      class="ui-dialog"
      style="--dialog-width: {width}"
    >
      <header class="dialog-header">
        <div>
          <Dialog.Title class="dialog-title">{title}</Dialog.Title>
          {#if description}<Dialog.Description class="dialog-description"
              >{description}</Dialog.Description
            >{/if}
        </div>
        <div class="close-slot">
          <Dialog.Close>
            {#snippet child({ props })}
              <IconButton {...props} icon="x" label={t("Close")} size="sm" />
            {/snippet}
          </Dialog.Close>
        </div>
      </header>
      {#if children}
        <div class="dialog-body">{@render children()}</div>
      {:else}
        <div class="dialog-spacer"></div>
      {/if}
      {#if footer}<footer class="dialog-footer">{@render footer()}</footer>{/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  .dialog-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-5) var(--inset) 0;
  }
  .dialog-header :global(.dialog-title) {
    margin: 0;
    padding-top: var(--space-1);
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.011em;
  }
  /* As tall as the title's first line, so the cross centres on it, and the
     cross itself ends on the inset. Flex rather than grid: a grid row would
     grow to the button and pin it to the top. */
  .close-slot {
    display: flex;
    align-items: center;
    flex: none;
    height: calc(var(--text-md) * 1.25);
    margin-top: var(--space-1);
    margin-inline-end: calc((1.125rem - var(--control-sm)) / 2);
  }
  .dialog-header :global(.dialog-description) {
    margin-top: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .dialog-body {
    padding: var(--space-4) var(--inset) var(--space-6);
  }
  .dialog-spacer {
    height: var(--space-6);
  }
  .dialog-footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-4) var(--inset);
    border-top: 1px solid var(--line);
    background: var(--surface-2);
  }
</style>
