<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { page } from "$app/state";
  import Brand from "$lib/components/Brand.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import { formatJakartaTime } from "../data";
  import { relativeTime } from "$lib/workspace/display-format.svelte";
  import { getWorkspace, sections } from "../workspace.svelte";
  import AccountMenu from "./AccountMenu.svelte";

  /** Phone chrome: a slim top bar and a bottom tab bar for the workspace places. */
  const ws = getWorkspace();
  const dueThisWeek = $derived(ws.dueThisWeek);
  /** The sidebar's sync line, folded into one button's name and state. */
  const refreshLabel = $derived(
    ws.refreshing
      ? t("Refreshing…")
      : ws.syncFailing
        ? ws.staleSince
          ? t("Some data is from {value1}. Refresh", {
              value1: formatJakartaTime(new Date(ws.staleSince)),
            })
          : t("Some data didn't load. Refresh")
        : ws.updatedAt
          ? t("Refresh. Updated {value1}", {
              value1: relativeTime(ws.updatedAt, ws.now),
            })
          : t("Refresh"),
  );
  const current = $derived(
    sections.find((section) => page.url.pathname.startsWith(section.href))?.id,
  );
</script>

<header class="topbar">
  <a href="/dashboard" class="brand" aria-label={t("MIA++, go to Today")}
    ><Brand /></a
  >
  <div class="tools">
    {#if ws.failedApps.length}
      <IconButton
        icon="warning-circle"
        weight="fill"
        label={t("Reconnect services")}
        class="warn"
        onclick={() => ws.reconnect()}
      />
    {:else if !ws.demo && ws.signedIn}
      <IconButton
        icon={ws.syncFailing ? "warning-circle" : "arrows-clockwise"}
        weight={ws.syncFailing ? "fill" : "regular"}
        label={refreshLabel}
        class={[ws.syncFailing && "warn", ws.refreshing && "refreshing"]
          .filter(Boolean)
          .join(" ")}
        disabled={!ws.canRefresh}
        onclick={() => ws.refresh()}
      />
    {/if}
    <IconButton
      icon="magnifying-glass"
      label={t("Search")}
      onclick={() => (ws.commandOpen = true)}
    />
    <AccountMenu compact />
  </div>
</header>

<nav class="tabbar" aria-label={t("Workspace")}>
  {#each sections as section (section.id)}
    {@const active = current === section.id}
    {@const label =
      "shortLabel" in section ? t(section.shortLabel) : t(section.label)}
    <a
      href={section.href}
      aria-current={active ? "page" : undefined}
      aria-label={section.id === "assignments" && dueThisWeek
        ? `${t(section.label)}, ${t("{dueThisWeek} to do in the next 7 days", { dueThisWeek })}`
        : t(section.label)}
    >
      <span class="tab-icon" aria-hidden="true">
        <Icon
          name={section.icon}
          size={20}
          weight={active ? "fill" : "regular"}
        />
        {#if section.id === "assignments" && dueThisWeek}
          <span class="count count-badge num">{dueThisWeek}</span>
        {/if}
      </span>
      <span>{label}</span>
    </a>
  {/each}
</nav>

<style>
  .topbar {
    position: sticky;
    top: 0;
    z-index: 30;
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: calc(3rem + env(safe-area-inset-top));
    padding: env(safe-area-inset-top) var(--space-2) 0 var(--space-4);
    border-bottom: 1px solid var(--line);
    background: color-mix(
      in oklch,
      var(--bg) var(--bar-fill, 92%),
      transparent
    );
    -webkit-backdrop-filter: var(--bar-blur);
    backdrop-filter: var(--bar-blur);
  }
  /* A flex box, not a line box: an inline line would sit the mark on the
     text baseline, a few pixels above the search and account buttons. */
  .brand {
    display: flex;
    align-items: center;
    min-height: 2.5rem;
    padding-inline-end: var(--space-2);
    border-radius: var(--radius-sm);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .tools :global(.warn) {
    color: var(--warning);
  }
  .tabbar {
    position: fixed;
    inset: auto 0 0;
    z-index: 30;
    display: grid;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    padding: var(--space-1) var(--space-1)
      calc(var(--space-1) + env(safe-area-inset-bottom));
    border-top: 1px solid var(--line);
    background: color-mix(
      in oklch,
      var(--bg-sidebar) var(--bar-fill, 94%),
      transparent
    );
    -webkit-backdrop-filter: var(--bar-blur);
    backdrop-filter: var(--bar-blur);
  }
  .tabbar a {
    position: relative;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 0.1875rem;
    min-height: 3rem;
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font-size: var(--text-2xs);
    font-weight: 500;
    transition:
      color var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out);
  }
  .tabbar a::before {
    content: "";
    position: absolute;
    top: calc(var(--space-1) * -1);
    left: 50%;
    width: 1.5rem;
    height: 2px;
    border-radius: var(--radius-2xs);
    background: var(--fg);
    opacity: 0;
    transform: translateX(-50%) scaleX(0.4);
    transition:
      opacity var(--dur-2) var(--ease-out),
      transform var(--dur-2) var(--ease-out);
  }
  .tabbar a[aria-current="page"]::before {
    opacity: 1;
    transform: translateX(-50%) scaleX(1);
  }
  .tab-icon {
    position: relative;
    display: inline-grid;
    place-items: center;
  }
  /* The sidebar's count, pinned to the icon's corner as in the rail. */
  .count {
    position: absolute;
    top: -0.25rem;
    right: -0.625rem;
    min-width: 1rem;
    height: 1rem;
    padding: 0 0.25rem;
    font-size: var(--text-3xs);
    box-shadow:
      inset 0 0 0 1px var(--line),
      0 0 0 2px var(--bg-sidebar);
  }
  /* Six labels share 320px: each clips rather than running into the next. */
  .tabbar span:not(.tab-icon):not(.count) {
    max-width: 100%;
    padding-inline: 0.125rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tools :global(.refreshing .icon) {
    animation: spin 900ms linear infinite;
  }
  @media (prefers-reduced-motion: reduce) {
    .tools :global(.refreshing .icon) {
      animation: none;
    }
  }
  .tabbar a[aria-current="page"] {
    color: var(--fg);
  }
  .tabbar a[aria-current="page"] :global(.icon) {
    color: var(--fg);
  }
  .tabbar a:active {
    background: var(--hover);
  }
  @media (forced-colors: active) {
    .count {
      border: 1px solid CanvasText;
    }
  }
</style>
