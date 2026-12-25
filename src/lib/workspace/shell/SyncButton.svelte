<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import { timeAgo } from "$lib/workspace/display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /** The sidebar's sync line as one button, for a phone's top bar and the
   *  folded sidebar: how fresh the data is, and a press to load it again. */
  let { tooltipSide }: { tooltipSide?: "bottom" | "right" } = $props();
  const ws = getWorkspace();

  const broken = $derived(ws.failedApps.length > 0);
  const failing = $derived(broken || ws.syncFailing);
  const label = $derived(
    broken
      ? ws.auth.offline
        ? t("Offline. Try again")
        : t("Reconnect services")
      : ws.refreshing
        ? t("Refreshing…")
        : ws.syncFailing
          ? ws.staleSince
            ? t("Some data is from {value1}. Refresh", {
                value1: timeAgo(ws.staleSince, ws.now),
              })
            : t("Some data didn't load. Refresh")
          : ws.updatedAt
            ? t("Refresh. Updated {value1}", {
                value1: timeAgo(ws.updatedAt, ws.now),
              })
            : t("Refresh"),
  );
</script>

<span class:failing class:refreshing={!broken && ws.refreshing}>
  <IconButton
    icon={failing ? "warning-circle" : "arrows-clockwise"}
    weight={failing ? "fill" : "regular"}
    {label}
    {tooltipSide}
    disabled={broken ? ws.auth.busy || ws.connecting : !ws.canRefresh}
    onclick={() => (broken ? ws.reconnect() : ws.refresh())}
  />
</span>

<style>
  span {
    display: contents;
  }
  .failing :global(.icon-btn) {
    color: var(--warning);
  }
  .refreshing :global(.icon) {
    animation: spin 900ms linear infinite;
  }
  @media (prefers-reduced-motion: reduce) {
    .refreshing :global(.icon) {
      animation: none;
    }
  }
</style>
