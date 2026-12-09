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
    sections.find((section) => page.url.pathname.startsWith(section.href))?.id,
  );
  const dueThisWeek = $derived(ws.dueThisWeek);

  let links = $state<HTMLAnchorElement[]>([]);
  let marker = $state({ y: 0, height: 0, visible: false });

  function measure() {
    const index = sections.findIndex((section) => section.id === current);
    const link = links[index];
    // Never read `marker` here: the caller is an effect, and reading what it
    // writes would make it re-run itself.
    if (link)
      marker = { y: link.offsetTop, height: link.offsetHeight, visible: true };
    else marker = { y: 0, height: 0, visible: false };
  }

  $effect(() => {
    void current;
    void collapsed;
    measure();
  });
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
        <Icon name="magnifying-glass" size={16} />
        <span class="label">{t("Search")}</span>
        <span class="label hint"><Kbd keys={[modKey(), "K"]} /></span>
      </button>
    {/snippet}
  </Tooltip>

  <nav aria-label={t("Workspace")} ontransitionend={measure}>
    <span
      class="marker"
      class:visible={marker.visible}
      style:transform={`translateY(${marker.y}px)`}
      style:height={`${marker.height}px`}
      aria-hidden="true"
    ></span>
    {#each sections as section, index (section.id)}
      {@const active = current === section.id}
      <Tooltip
        label={t(section.label)}
        keys={["G", section.key]}
        side="right"
        disabled={!collapsed}
      >
        {#snippet trigger(props)}
          <a
            {...props}
            bind:this={links[index]}
            href={section.href}
            aria-current={active ? "page" : undefined}
            aria-label={collapsed ? t(section.label) : undefined}
          >
            <Icon
              name={section.icon}
              size={20}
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
    position: sticky;
    top: 0;
    z-index: 25;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    width: var(--sidebar-width);
    height: 100dvh;
    padding: var(--space-2) var(--space-2) var(--space-2);
    background: var(--bg-sidebar);
    border-right: 1px solid var(--line);
    transition: width var(--dur-3) var(--ease-out);
    overflow: hidden;
  }
  .collapsed {
    width: var(--sidebar-rail);
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
    height: 2.25rem;
    margin-bottom: var(--space-1);
    padding-inline-start: var(--space-2);
  }
  .collapsed .top {
    flex-direction: column;
    height: auto;
    padding: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    height: 2rem;
    min-width: 0;
    border-radius: var(--radius-sm);
  }
  .collapsed .brand {
    justify-content: center;
    width: 2.25rem;
  }
  .collapsed :global(.toggle) {
    margin-block: var(--space-1);
  }
  .search,
  nav a {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    height: 2rem;
    padding: 0 var(--space-2);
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
    margin-bottom: var(--space-2);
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
    gap: 1px;
  }
  .marker {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    border-radius: var(--radius-sm);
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
    top: 0.0625rem;
    right: 0.0625rem;
    min-width: 0.9375rem;
    height: 0.9375rem;
    padding: 0 0.1875rem;
    font-size: var(--text-3xs);
    box-shadow:
      inset 0 0 0 1px var(--line),
      0 0 0 2px var(--bg-sidebar);
  }
  .foot {
    display: grid;
    gap: var(--space-1);
    margin-top: auto;
    padding-top: var(--space-2);
    border-top: 1px solid var(--line);
  }
  @media (forced-colors: active) {
    nav a[aria-current="page"] {
      outline: 2px solid Highlight;
    }
  }
</style>
