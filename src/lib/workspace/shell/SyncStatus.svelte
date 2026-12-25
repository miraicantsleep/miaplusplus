<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { appNames } from "$lib/auth.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import { timeAgo } from "$lib/workspace/display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import SyncButton from "./SyncButton.svelte";

  /** Honest data state in one line: sample, connecting, failing, or synced. */
  let { collapsed = false }: { collapsed?: boolean } = $props();
  const ws = getWorkspace();

  const state = $derived.by(() => {
    if (ws.demo)
      return {
        tone: "neutral",
        text: t("Sample data"),
        detail: t(
          "This browser preview shows sample data. Sign in from the MIA++ app to see your own.",
        ),
      } as const;
    if (ws.auth.offline && !ws.auth.busy)
      return {
        tone: "warning",
        text: t("Offline"),
        detail: serviceMessage(ws.auth.status.message ?? ""),
      } as const;
    if (ws.failedApps.length && !ws.auth.offline)
      return {
        tone: "warning",
        text:
          ws.failedApps.length === 1
            ? t("{value1} needs attention", {
                value1: appNames[ws.failedApps[0].app],
              })
            : t("{value1} services need attention", {
                value1: ws.failedApps.length,
              }),
        detail: t("Reconnect to load the missing data."),
      } as const;
    // "checking" is also how a page starts, before it knows of any sign-in.
    if (ws.connecting || ws.auth.offline || ws.auth.status.state === "checking")
      return {
        tone: "busy",
        text: t("Connecting to ITS…"),
        detail:
          ws.skemRequired === false
            ? t("Signing in to MIA and Classroom.")
            : t("Signing in to MIA, Classroom and Kemahasiswaan."),
      } as const;
    if (ws.refreshing)
      return {
        tone: "busy",
        text: t("Refreshing…"),
        detail: t("Loading the latest data."),
      } as const;
    // One fresh source must not hide one that failed to refresh.
    if (ws.syncFailing)
      return {
        tone: "warning",
        text: ws.staleSince
          ? t("Some data is from {value1}", {
              value1: timeAgo(ws.staleSince, ws.now),
            })
          : t("Some data didn't load"),
        detail: t(
          "Some data didn't refresh. The page shows where to try again.",
        ),
      } as const;
    return {
      tone: "ok",
      text: ws.updatedAt
        ? t("Updated {value1}", { value1: timeAgo(ws.updatedAt, ws.now) })
        : t("Connected"),
      detail:
        ws.skemRequired === false
          ? t("MIA and Classroom are connected.")
          : t("MIA, Classroom and Kemahasiswaan are connected."),
    } as const;
  });

  function act() {
    if (ws.failedApps.length) ws.reconnect();
    else ws.refresh();
  }
  const actionable = $derived(
    !ws.demo &&
      (ws.failedApps.length ? !ws.auth.busy && !ws.connecting : ws.canRefresh),
  );
  const actionLabel = $derived(
    ws.auth.offline
      ? t("Try again")
      : ws.failedApps.length
        ? t("Reconnect services")
        : t("Refresh data"),
  );
</script>

{#if collapsed && !ws.demo && ws.hasAccount && (ws.failedApps.length || !ws.connecting)}
  <!-- Folded, the line is one button, as on a phone. -->
  <div class="sync collapsed"><SyncButton tooltipSide="right" /></div>
{:else}
  <Tooltip
    label={collapsed ? `${state.text}. ${state.detail}` : state.detail}
    side="right"
  >
    {#snippet trigger(props)}
      <div
        class={["sync", state.tone]}
        class:collapsed
        {...props}
        role="status"
      >
        <span class="glyph">
          {#if state.tone === "busy"}<Spinner size={18} />
          {:else if state.tone === "warning"}<Icon
              name="warning-circle"
              weight="fill"
              size={18}
            />
          {:else if state.tone === "neutral"}<Icon name="info" size={18} />
          {:else}<Icon name="check-circle" weight="fill" size={18} />{/if}
        </span>
        <span class="text" class:sr-only={collapsed}>{state.text}</span>
        {#if actionable && !collapsed}
          <button
            type="button"
            class="icon-btn act"
            aria-label={actionLabel}
            title={actionLabel}
            onclick={act}
          >
            <Icon name="arrows-clockwise" size={18} />
          </button>
        {/if}
      </div>
    {/snippet}
  </Tooltip>
{/if}

<style>
  .sync {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--control-row);
    padding: var(--space-1-5) var(--space-1) var(--space-1-5) var(--space-2-5);
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .collapsed {
    justify-content: center;
    padding: 0;
  }
  .glyph {
    display: grid;
    place-items: center;
    width: 1.25rem;
  }
  .ok .glyph {
    color: var(--success);
  }
  .warning {
    background: var(--warning-soft);
    color: var(--fg);
  }
  .warning .glyph {
    color: var(--warning);
  }
  .text {
    flex: 1;
    min-width: 0;
    line-height: 1.35;
  }
  .act {
    --size: var(--control-sm);
    border-radius: var(--radius-xs);
  }
</style>
