<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Icon from "./Icon.svelte";
  import Kbd from "./Kbd.svelte";

  let {
    value = $bindable(""),
    label,
    placeholder,
    shortcut,
    ref = $bindable(),
  }: {
    value?: string;
    label: string;
    placeholder?: string;
    shortcut?: string;
    ref?: HTMLInputElement;
  } = $props();

  function clear() {
    value = "";
    ref?.focus();
  }
</script>

<label class="field tap">
  <span class="sr-only">{label}</span>
  <Icon name="magnifying-glass" size={20} />
  <input
    bind:this={ref}
    bind:value
    type="search"
    {placeholder}
    autocomplete="off"
    spellcheck="false"
    onkeydown={(event) => {
      if (event.key === "Escape" && value) {
        event.stopPropagation();
        value = "";
      }
    }}
  />
  {#if value}
    <button
      type="button"
      class="icon-btn clear"
      aria-label={t("Clear search")}
      onclick={clear}
    >
      <Icon name="x" size={16} />
    </button>
  {:else if shortcut}
    <span class="hint" aria-hidden="true"><Kbd keys={[shortcut]} /></span>
  {/if}
</label>

<style>
  .field {
    display: flex;
    align-items: center;
    gap: var(--space-2-5);
    height: var(--control-md);
    padding: 0 var(--space-3);
    border: 1px solid var(--control-edge);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--fg-muted);
    transition: border-color var(--dur-1) var(--ease-out);
  }
  /* The transparent outline turns solid in forced colours. */
  .field:focus-within {
    outline: 2px solid transparent;
    outline-offset: 2px;
    border-color: var(--ring);
    box-shadow: 0 0 0 3px color-mix(in oklch, var(--ring) 18%, transparent);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: 400 var(--text-sm) / 1 var(--font-sans);
    text-overflow: ellipsis;
  }
  input::-webkit-search-cancel-button {
    display: none;
  }
  .clear {
    --size: 1.75rem;
    margin-inline-end: calc(var(--space-1) * -1);
    border-radius: var(--radius-xs);
  }
  .hint {
    display: inline-flex;
    flex: none;
  }
  @media (pointer: coarse) {
    .clear {
      --size: 2.25rem;
    }
    .hint {
      display: none;
    }
  }
  @media (max-width: 47.99rem) {
    .hint {
      display: none;
    }
  }
</style>
