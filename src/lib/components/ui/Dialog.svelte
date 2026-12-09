<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { Dialog } from "bits-ui";
  import type { Snippet } from "svelte";
  import IconButton from "./IconButton.svelte";

  let {
    open = $bindable(false),
    title,
    description,
    hideHeader = false,
    width = "28rem",
    position = "center",
    onclosed,
    children,
    footer,
  }: {
    open?: boolean;
    title: string;
    description?: string;
    /** Keep the title for assistive technology only. */
    hideHeader?: boolean;
    width?: string;
    position?: "center" | "top";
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
      class={["ui-dialog", position === "top" && "top"]}
      style="--dialog-width: {width}"
    >
      {#if hideHeader}
        <Dialog.Title class="sr-only">{title}</Dialog.Title>
        {#if description}<Dialog.Description class="sr-only"
            >{description}</Dialog.Description
          >{/if}
      {:else}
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
      {/if}
      {#if children}
        <div class={hideHeader ? "dialog-bare" : "dialog-body"}>
          {@render children()}
        </div>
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
    padding: var(--space-4) var(--space-4) 0 var(--space-5);
  }
  .dialog-header :global(.dialog-title) {
    margin: 0;
    padding-top: var(--space-1);
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.011em;
  }
  /* As tall as the title's first line, so the close button centres on it
     at any size: 24px with a mouse, a full touch target on a phone. Flex
     rather than grid: a grid row would grow to the button and pin it to
     the top. */
  .close-slot {
    display: flex;
    align-items: center;
    flex: none;
    height: calc(var(--text-md) * 1.25);
    margin-top: var(--space-1);
  }
  .dialog-header :global(.dialog-description) {
    margin-top: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .dialog-body {
    padding: var(--space-4) var(--space-5) var(--space-5);
  }
  .dialog-spacer {
    height: var(--space-5);
  }
  .dialog-footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-5);
    border-top: 1px solid var(--line);
    background: var(--surface-2);
  }
</style>
