<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { Dialog } from "bits-ui";
  import type { Snippet } from "svelte";
  import IconButton from "./IconButton.svelte";

  /**
   * A side sheet on desktop and a bottom sheet on phones: a peek at one item
   * without leaving the page underneath.
   */
  let {
    open = $bindable(false),
    title,
    onclosed,
    header,
    children,
    footer,
  }: {
    open?: boolean;
    title: string;
    onclosed?: () => void;
    header?: Snippet;
    children: Snippet;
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
      class="ui-sheet"
    >
      <div class="sheet-top">
        <div class="sheet-header">{@render header?.()}</div>
        <Dialog.Close>
          {#snippet child({ props })}
            <IconButton {...props} icon="x" label={t("Close")} keys={["Esc"]} />
          {/snippet}
        </Dialog.Close>
      </div>
      <Dialog.Title class="sheet-title">{title}</Dialog.Title>
      <div class="sheet-body">{@render children()}</div>
      {#if footer}<footer class="sheet-footer">{@render footer()}</footer>{/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  /* The cross ends on the inset; what can be pressed around it reaches
     past. */
  .sheet-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-3) var(--inset) 0;
    padding-inline-end: calc(var(--inset) - (var(--control-md) - 1.25rem) / 2);
  }
  .sheet-header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  :global(.ui-sheet .sheet-title) {
    margin: 0;
    padding: var(--space-3) var(--inset) var(--space-2);
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
  }
  /* The gap under the title is the title's own, so what scrolls never runs
     along its letters. */
  .sheet-body {
    flex: 1;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 0 var(--inset) var(--inset);
  }
  .sheet-footer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-4) var(--inset);
    border-top: 1px solid var(--line);
  }
  @media (max-width: 47.99rem) {
    :global(.ui-sheet)::before {
      content: "";
      flex: none;
      align-self: center;
      width: 2.25rem;
      height: 0.25rem;
      margin-top: var(--space-2);
      border-radius: var(--radius-pill);
      background: var(--line-strong);
    }
    .sheet-top {
      padding-block-start: var(--space-1);
    }
    :global(.ui-sheet .sheet-title) {
      padding-block-start: var(--space-2);
    }
    .sheet-footer {
      padding-block: var(--space-3);
    }
    /* Actions share each row to the sheet's edges, so a ghost action that
       wraps lines up with the rest instead of sitting inset by its padding. */
    .sheet-footer > :global(.btn) {
      flex: 1 1 auto;
    }
  }
</style>
