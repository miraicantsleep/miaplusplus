<script lang="ts">
  import { appNames } from "$lib/auth.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import { relativeTime } from "../format";
  import { getWorkspace } from "../workspace.svelte";

  /** Honest data state in one line: sample, connecting, failing, or synced. */
  let { collapsed = false }: { collapsed?: boolean } = $props();
  const ws = getWorkspace();

  const state = $derived.by(() => {
    if (ws.demo)
      return {
        tone: "neutral",
        text: "Sample data",
        detail:
          "This browser preview shows sample data. Sign in from the MIA++ app to see your own.",
      } as const;
    if (ws.failedApps.length)
      return {
        tone: "warning",
        text:
          ws.failedApps.length === 1
            ? `${appNames[ws.failedApps[0].app]} needs attention`
            : `${ws.failedApps.length} services need attention`,
        detail: "Reconnect to load the missing data.",
      } as const;
    if (ws.connecting)
      return {
        tone: "busy",
        text: "Connecting to ITS…",
        detail: "Signing in to MIA, Classroom and Kemahasiswaan.",
      } as const;
    if (ws.refreshing)
      return {
        tone: "busy",
        text: "Refreshing…",
        detail: "Loading the latest data.",
      } as const;
    return {
      tone: "ok",
      text: ws.updatedAt
        ? `Updated ${relativeTime(ws.updatedAt, ws.now)}`
        : "Connected",
      detail: "MIA, Classroom and Kemahasiswaan are connected.",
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
    ws.failedApps.length ? "Reconnect services" : "Refresh data",
  );
</script>

<Tooltip
  label={collapsed ? `${state.text}. ${state.detail}` : state.detail}
  side="right"
>
  {#snippet trigger(props)}
    <div class={["sync", state.tone]} class:collapsed {...props} role="status">
      <span class="glyph">
        {#if state.tone === "busy"}<Spinner size={14} />
        {:else if state.tone === "warning"}<Icon
            name="warning-circle"
            weight="fill"
            size={14}
          />
        {:else if state.tone === "neutral"}<Icon name="info" size={14} />
        {:else}<Icon name="check-circle" weight="fill" size={14} />{/if}
      </span>
      <span class="text" class:sr-only={collapsed}>{state.text}</span>
      {#if actionable && !collapsed}
        <button
          type="button"
          class="act"
          aria-label={actionLabel}
          title={actionLabel}
          onclick={act}
        >
          <Icon name="arrows-clockwise" size={14} />
        </button>
      {/if}
    </div>
  {/snippet}
</Tooltip>

<style>
  .sync {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 2rem;
    padding: 0 var(--space-1) 0 var(--space-2);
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
    width: 1rem;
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .act {
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    border: 0;
    border-radius: var(--radius-xs);
    background: transparent;
    color: var(--fg-muted);
  }
  .act:hover {
    background: var(--hover);
    color: var(--fg);
  }
</style>
