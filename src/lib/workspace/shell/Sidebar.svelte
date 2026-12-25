<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { page } from "$app/state";
  import Brand from "$lib/components/Brand.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import { modKey } from "../keys";
  import { getWorkspace, sections } from "../workspace.svelte";
  import AccountMenu from "./AccountMenu.svelte";
  import SyncStatus from "./SyncStatus.svelte";

  const ws = getWorkspace();
  const collapsed = $derived(ws.sidebarCollapsed || ws.railOnly);
  const current = $derived(
    sections.findIndex((section) => page.url.pathname.startsWith(section.href)),
  );
  const dueThisWeek = $derived(ws.dueThisWeek);
</script>

<aside class="sidebar" class:collapsed aria-label={t("Sidebar")}>
  <div class="top">
    <a class="brand" href="/dashboard" aria-label={t("MIA++, go to Today")}>
      <Brand compact={collapsed} />
    </a>
    {#if !ws.railOnly}<IconButton
        class="toggle"
        icon="sidebar-simple"
        label={collapsed ? t("Expand sidebar") : t("Collapse sidebar")}
        keys={["["]}
        tooltipSide="right"
        onclick={() => ws.toggleSidebar()}
      />{/if}
  </div>

  <Tooltip
    label={t("Search")}
    keys={[modKey(), "K"]}
    side="right"
    disabled={!collapsed}
  >
    {#snippet trigger(props)}
      <button
        {...props}
        type="button"
        class="search"
        aria-label={t("Search")}
        aria-keyshortcuts="Control+K Meta+K"
        onclick={() => (ws.commandOpen = true)}
      >
        <Icon name="magnifying-glass" size={20} />
        <span class="label">{t("Search")}</span>
        <span class="label hint"><Kbd keys={[modKey(), "K"]} /></span>
      </button>
    {/snippet}
  </Tooltip>

  <nav aria-label={t("Workspace")}>
    <span
      class="marker"
      class:visible={current >= 0}
      style:--at={Math.max(0, current)}
      aria-hidden="true"
    ></span>
    {#each sections as section, index (section.id)}
      {@const active = current === index}
      <Tooltip
        label={t(section.label)}
        keys={["G", section.key]}
        side="right"
        disabled={!collapsed}
      >
        {#snippet trigger(props)}
          <a
            {...props}
            href={section.href}
            aria-current={active ? "page" : undefined}
            aria-label={collapsed ? t(section.label) : undefined}
          >
            <Icon
              name={section.icon}
              size={24}
              weight={active ? "fill" : "regular"}
            />
            <span class="label">{t(section.label)}</span>
            {#if section.id === "assignments" && dueThisWeek}
              <span
                class="count count-badge num"
                title={t("{dueThisWeek} to do in the next 7 days", {
                  dueThisWeek,
                })}
                >{dueThisWeek}<span class="sr-only">
                  {t("to do in the next 7 days")}</span
                ></span
              >
            {/if}
          </a>
        {/snippet}
      </Tooltip>
    {/each}
  </nav>

  <div class="foot">
    <SyncStatus {collapsed} />
    <AccountMenu {collapsed} />
  </div>
</aside>

<style>
  .sidebar {
    --row: var(--control-lg);
    --between: var(--space-0-5);
    position: sticky;
    top: 0;
    z-index: 25;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    width: var(--sidebar-width);
    height: 100dvh;
    padding: var(--space-4) var(--space-3) var(--space-3);
    background: var(--bg-sidebar);
    border-right: 1px solid var(--line);
    transition: width var(--dur-3) var(--ease-out);
    overflow: hidden auto;
    scrollbar-width: none;
  }
  .sidebar > :global(*) {
    flex: none;
  }
  .collapsed {
    width: var(--sidebar-rail);
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
    height: var(--control-row);
    margin-bottom: var(--space-3);
    padding-inline-start: var(--space-2-5);
  }
  .collapsed .top {
    flex-direction: column;
    height: auto;
    padding: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    height: var(--control-row);
    min-width: 0;
    border-radius: var(--radius-sm);
  }
  .collapsed .brand {
    justify-content: center;
    width: var(--control-row);
  }
  .collapsed :global(.toggle) {
    margin-block: var(--space-1);
  }
  .search,
  nav a {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: var(--row);
    padding: 0 var(--space-2-5);
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font: 500 var(--text-sm) / 1 var(--font-sans);
    white-space: nowrap;
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .search {
    width: 100%;
    margin-bottom: var(--space-3);
    border: 1px solid var(--line);
    background: var(--surface);
    box-shadow: var(--shadow-xs);
  }
  .search:hover {
    border-color: var(--line-strong);
    color: var(--fg);
  }
  .hint {
    margin-inline-start: auto;
  }
  nav {
    position: relative;
    display: grid;
    gap: var(--between);
  }
  /* As tall as a row, so it stands on any of them without being measured. */
  .marker {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: var(--row);
    border-radius: var(--radius-sm);
    transform: translateY(calc(var(--at) * (100% + var(--between))));
    background: var(--active);
    opacity: 0;
    transition:
      transform var(--dur-3) var(--ease-out),
      opacity var(--dur-2) var(--ease-out);
  }
  .marker.visible {
    opacity: 1;
  }
  nav a:hover {
    color: var(--fg);
    background: var(--hover);
  }
  nav a[aria-current="page"] {
    color: var(--fg);
    background: transparent;
  }
  nav a[aria-current="page"] :global(.icon) {
    color: var(--fg);
  }
  .count {
    margin-inline-start: auto;
  }
  .collapsed .label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
  }
  .collapsed .search,
  .collapsed nav a {
    justify-content: center;
    padding: 0;
  }
  .collapsed .count {
    position: absolute;
    top: 0.125rem;
    right: 0.125rem;
    min-width: 1.25rem;
    height: 1.25rem;
    padding: 0 0.25rem;
    font-size: var(--text-3xs);
    box-shadow:
      inset 0 0 0 1px var(--line),
      0 0 0 2px var(--bg-sidebar);
  }
  .foot {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    margin-top: auto;
    padding-top: var(--space-2);
    border-top: 1px solid var(--line);
  }
  /* A phone on its side: everything down to the account still fits, or is a
     short scroll away. */
  @media (max-height: 31rem) {
    .sidebar {
      --row: var(--control-sm);
      --between: 0px;
      gap: 0;
      padding-block: var(--space-2);
    }
    .top,
    .search {
      margin-bottom: 0;
    }
    .brand {
      height: var(--row);
    }
    .foot {
      gap: 0;
      padding-top: var(--space-1);
    }
  }
  @media (forced-colors: active) {
    nav a[aria-current="page"] {
      outline: 2px solid Highlight;
      color: HighlightText;
      forced-color-adjust: none;
    }
    nav a[aria-current="page"] :global(.icon) {
      color: HighlightText;
    }
  }
</style>
