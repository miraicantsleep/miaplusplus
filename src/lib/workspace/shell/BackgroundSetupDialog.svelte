<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { background } from "../background.svelte";

  let runInBackground = $state(true);
  let autostart = $state(false);
  let saving = $state(false);
  let saved = false;

  $effect(() => {
    if (background.setupOpen) {
      runInBackground = background.runInBackground;
      autostart = background.autostart;
      saved = false;
    }
  });

  async function save() {
    if (saving) return;
    saving = true;
    saved = true;
    try {
      await background.completeSetup({ runInBackground, autostart });
    } finally {
      saving = false;
    }
  }

  function toggleAutostart() {
    autostart = !autostart;
    if (autostart && !runInBackground) {
      runInBackground = true;
    }
  }
</script>

<Dialog
  bind:open={background.setupOpen}
  title={t("Run MIA++ in the background?")}
  description={t(
    "Keep MIA++ in the system tray to refresh classes, deadlines, and materials automatically. You can change this anytime from your profile menu.",
  )}
  width="28rem"
  onclosed={() => {
    if (!saved) background.dismissSetup();
  }}
>
  <div class="options">
    <button
      type="button"
      role="switch"
      class="option"
      aria-checked={runInBackground}
      onclick={() => (runInBackground = !runInBackground)}
    >
      <Icon name="desktop" size={18} />
      <span class="copy">
        <span class="title">{t("Run in background")}</span>
        <span class="detail"
          >{t(
            "Minimize to system tray when closed and refresh data periodically.",
          )}</span
        >
      </span>
      <span class="switch" class:on={runInBackground} aria-hidden="true"></span>
    </button>

    <button
      type="button"
      role="switch"
      class="option"
      aria-checked={autostart}
      onclick={toggleAutostart}
    >
      <Icon name="arrows-clockwise" size={18} />
      <span class="copy">
        <span class="title">{t("Start automatically")}</span>
        <span class="detail"
          >{t(
            "Launch quietly in the background when you sign in to this computer.",
          )}</span
        >
      </span>
      <span class="switch" class:on={autostart} aria-hidden="true"></span>
    </button>
  </div>

  {#snippet footer()}
    <Button
      variant="ghost"
      disabled={saving}
      onclick={() => background.dismissSetup()}>{t("Not now")}</Button
    >
    <Button variant="primary" loading={saving} onclick={() => void save()}
      >{t("Save preferences")}</Button
    >
  {/snippet}
</Dialog>

<style>
  .options {
    display: grid;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    overflow: hidden;
  }
  .option {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-3);
    border: 0;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .option + .option {
    border-top: 1px solid var(--line);
  }
  .option:hover {
    background: var(--hover);
  }
  .option :global(.icon) {
    color: var(--fg-muted);
    flex: none;
  }
  .copy {
    display: grid;
    flex: 1;
    min-width: 0;
    gap: 0.125rem;
  }
  .title {
    font-size: var(--text-sm);
    font-weight: 500;
    line-height: 1.3;
  }
  .detail {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    line-height: 1.35;
  }
  .switch {
    position: relative;
    flex: none;
    width: 2.125rem;
    height: 1.25rem;
    border-radius: var(--radius-pill);
    background: var(--line-strong);
    transition: background-color var(--dur-2) var(--ease-out);
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 0.125rem;
    left: 0.125rem;
    width: 1rem;
    height: 1rem;
    border-radius: 50%;
    background: var(--surface);
    transition: translate var(--dur-2) var(--ease-out);
  }
  .switch.on {
    background: var(--primary);
  }
  .switch.on::after {
    translate: 0.875rem 0;
    background: var(--primary-on);
  }
</style>
