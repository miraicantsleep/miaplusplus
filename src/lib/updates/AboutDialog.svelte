<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { openExternalUrl } from "$lib/open-url";
  import { tick } from "svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { android } from "$lib/platform";
  import { updates } from "./updates.svelte";

  const version = __APP_VERSION__;
  const native = isTauri();
  const repoUrl = "https://github.com/miraicantsleep/miaplusplus";
  const releasesUrl = `${repoUrl}/releases`;
  const phase = $derived(updates.phase);

  let updateActionHost = $state<HTMLElement | null>(null);
  let previousKind = $state(updates.phase.kind);

  function openLink(event: MouseEvent, url: string) {
    if (!native) return;
    event.preventDefault();
    void openExternalUrl(url).catch(() => {});
  }

  $effect(() => {
    const kind = phase.kind;
    const prev = previousKind;
    previousKind = kind;
    if (!updates.open || prev !== "checking" || kind === "checking") return;
    if (
      document.activeElement &&
      document.activeElement !== document.body &&
      !updateActionHost?.contains(document.activeElement)
    )
      return;
    void tick().then(() => {
      updateActionHost?.querySelector<HTMLElement>("button, a")?.focus();
    });
  });
</script>

<Dialog bind:open={updates.open} title={t("About")} width="25rem">
  <div class="about">
    <div class="identity">
      <img src="/favicon.png?v=2" width="40" height="40" alt="" class="logo" />
      <div class="copy">
        <div class="title-row">
          <span class="app-name">MIA++</span>
          <span class="version num">v{version}</span>
        </div>
        <p class="desc">
          {t("Independent student project, not affiliated with ITS.")}
        </p>
      </div>
    </div>

    <div class="divider"></div>

    {#if phase.kind === "failed"}
      <Notice tone="danger" live>
        {t("Couldn't check for updates. Try again.")}
        {#snippet action()}
          <Button variant="secondary" size="sm" onclick={() => updates.check()}>
            {t("Try again")}
          </Button>
        {/snippet}
      </Notice>
    {:else}
      <div class="update-row">
        <div class="update-info" aria-live="polite" aria-atomic="true">
          {#if phase.kind === "ready"}
            <p class="status ready">
              {t("Version {version} is ready", { version: phase.version })}
            </p>
            <p class="note">
              {android
                ? phase.silent
                  ? t("Installs when you leave MIA++.")
                  : t("Installs when you tap Update now.")
                : t("Installs when you close MIA++.")}
            </p>
          {:else if phase.kind === "checking"}
            <p class="status">
              {phase.downloading
                ? t("Downloading update…")
                : t("Checking for updates…")}
            </p>
          {:else if phase.kind === "latest"}
            <p class="status ok">
              <Icon name="check-circle" size={16} weight="fill" />
              <span>{t("Up to date")}</span>
            </p>
          {:else if phase.kind === "idle"}
            <p class="status">{t("Updates")}</p>
          {:else}
            <p class="status">{t("Updates")}</p>
            <p class="note">{t("Get newer versions on GitHub.")}</p>
          {/if}
        </div>

        <div class="update-action" bind:this={updateActionHost}>
          {#if phase.kind === "ready"}
            <Button
              variant="primary"
              loading={phase.restarting}
              onclick={() => updates.restart()}
            >
              {android ? t("Update now") : t("Restart now")}
            </Button>
          {:else if phase.kind === "unsupported"}
            <Button
              variant="secondary"
              iconRight="arrow-square-out"
              href={releasesUrl}
              target="_blank"
              rel="noopener noreferrer"
              onclick={(event: MouseEvent) => openLink(event, releasesUrl)}
            >
              {t("Releases")}
            </Button>
          {:else}
            <Button
              variant="primary"
              loading={phase.kind === "checking"}
              onclick={() => updates.check()}
            >
              {t("Check for updates")}
            </Button>
          {/if}
        </div>
      </div>
    {/if}
  </div>

  {#snippet footer()}
    <Button
      variant="ghost"
      size="sm"
      iconRight="arrow-square-out"
      href={repoUrl}
      target="_blank"
      rel="noopener noreferrer"
      onclick={(event: MouseEvent) => openLink(event, repoUrl)}
    >
      {t("Source")}
    </Button>
    {#if phase.kind !== "unsupported"}
      <Button
        variant="ghost"
        size="sm"
        iconRight="arrow-square-out"
        href={releasesUrl}
        target="_blank"
        rel="noopener noreferrer"
        onclick={(event: MouseEvent) => openLink(event, releasesUrl)}
      >
        {t("Releases")}
      </Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .about {
    display: grid;
    gap: var(--space-4);
  }

  .identity {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
  }

  .logo {
    width: 2.5rem;
    height: 2.5rem;
    flex: none;
    border-radius: var(--radius-md);
  }

  .copy {
    min-width: 0;
    display: grid;
    gap: var(--space-1);
  }

  .title-row {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .app-name {
    font: 600 var(--text-md) / 1.25 var(--font-sans);
    letter-spacing: -0.011em;
    color: var(--fg);
  }

  .version {
    font-size: var(--text-xs);
    color: var(--fg-muted);
  }

  .desc {
    margin: 0;
    font-size: var(--text-sm);
    line-height: 1.45;
    color: var(--fg-muted);
  }

  .divider {
    height: 1px;
    background: var(--line);
  }

  .update-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .update-info {
    flex: 1 1 10rem;
    min-width: 0;
    display: grid;
    gap: var(--space-0-5);
  }

  .status {
    margin: 0;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    font: 500 var(--text-sm) / 1.35 var(--font-sans);
    color: var(--fg);
  }

  .status.ok {
    color: var(--success);
  }

  .status.ready {
    color: var(--accent-ink);
  }

  .note {
    margin: 0;
    font-size: var(--text-xs);
    line-height: 1.45;
    color: var(--fg-muted);
  }

  .update-action {
    flex: none;
  }

  @media (max-width: 25rem) {
    .update-action {
      width: 100%;
    }
    .update-action :global(.ui-btn) {
      width: 100%;
    }
  }
</style>
