<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { openExternalUrl } from "$lib/open-url";
  import { tick } from "svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { android } from "$lib/platform";
  import { updates } from "./updates.svelte";

  const version = __APP_VERSION__;
  const native = isTauri();
  const repoUrl = "https://github.com/miraicantsleep/miaplusplus";
  const releasesUrl = `${repoUrl}/releases`;
  const phase = $derived(updates.phase);

  let updateHost = $state<HTMLElement | null>(null);
  let previousKind = updates.phase.kind;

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
      !updateHost?.contains(document.activeElement)
    )
      return;
    void tick().then(() => {
      updateHost?.querySelector<HTMLElement>("button, a")?.focus();
    });
  });
</script>

<Dialog bind:open={updates.open} title={t("About")} width="30rem">
  <div class="line">
    <span class="row-lead">
      <img src="/favicon.png?v=2" width="48" height="48" alt="" />
    </span>
    <div class="row-main">
      <p class="app">
        MIA++ <span class="version num">v{version}</span>
      </p>
      <p class="row-sub">
        {t("Independent student project, not affiliated with ITS.")}
      </p>
    </div>
  </div>

  <div class="update" bind:this={updateHost}>
    <div class="line">
      <span class={["row-lead", phase.kind]}>
        {#if phase.kind === "checking"}
          <Spinner size={24} />
        {:else if phase.kind === "latest"}
          <Icon name="check-circle" size={24} weight="fill" />
        {:else if phase.kind === "failed"}
          <Icon name="warning-circle" size={24} />
        {:else}
          <Icon name="download-simple" size={24} />
        {/if}
      </span>
      <div class="row-main" aria-live="polite" aria-atomic="true">
        {#if phase.kind === "ready"}
          <p class="row-title">
            {t("Version {version} is ready", { version: phase.version })}
          </p>
          <p class="row-sub">
            {android
              ? phase.silent
                ? t("Installs when you leave MIA++.")
                : t("Installs when you tap Update now.")
              : t("Installs when you quit MIA++.")}
          </p>
        {:else if phase.kind === "checking"}
          <p class="row-title">
            {phase.downloading
              ? t("Downloading update…")
              : t("Checking for updates…")}
          </p>
        {:else if phase.kind === "latest"}
          <p class="row-title">{t("Up to date")}</p>
        {:else if phase.kind === "failed"}
          <p class="row-title">
            {t("Couldn't check for updates. Try again.")}
          </p>
        {:else}
          <p class="row-title">{t("Updates")}</p>
          {#if phase.kind === "unsupported"}
            <p class="row-sub">{t("Get newer versions on GitHub.")}</p>
          {/if}
        {/if}
      </div>
    </div>

    <div class="update-action">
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
          {phase.kind === "failed" ? t("Try again") : t("Check for updates")}
        </Button>
      {/if}
    </div>
  </div>

  {#snippet footer()}
    <Button
      variant="ghost"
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
  p {
    margin: 0;
  }
  /* The app and its updates keep to the two lines of every row. */
  .line {
    display: flex;
    flex: 1 1 15rem;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
  }
  img {
    width: 3rem;
    height: 3rem;
  }
  .app {
    font-size: var(--text-lg);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.011em;
  }
  .version {
    margin-inline-start: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    font-weight: 400;
    letter-spacing: 0;
  }
  /* The dialog is the frame, so the line between runs to its edges. */
  .update {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4);
    margin: var(--space-5) calc(var(--inset) * -1) 0;
    padding: var(--space-5) var(--inset) 0;
    border-top: 1px solid var(--line);
  }
  .latest {
    color: var(--success);
  }
  .ready {
    color: var(--accent-ink);
  }
  .failed {
    color: var(--danger);
  }
  .update-action {
    display: flex;
  }
  /* A phone has the button under the words, so it starts where they do. */
  @media (max-width: 47.99rem) {
    .update-action {
      margin-inline-start: var(--keyline);
    }
  }
</style>
