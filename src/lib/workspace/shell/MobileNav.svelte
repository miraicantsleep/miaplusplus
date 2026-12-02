<script lang="ts">
  import { page } from "$app/state";
  import Brand from "$lib/components/Brand.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import { getWorkspace, sections } from "../workspace.svelte";
  import AccountMenu from "./AccountMenu.svelte";

  /** Phone chrome: a slim top bar and a bottom tab bar for the five places. */
  const ws = getWorkspace();
  const current = $derived(
    sections.find((section) => page.url.pathname.startsWith(section.href))?.id,
  );
</script>

<header class="topbar">
  <a href="/dashboard" class="brand" aria-label="MIA++, go to Today"
    ><Brand /></a
  >
  <div class="tools">
    {#if ws.failedApps.length}
      <IconButton
        icon="warning-circle"
        weight="fill"
        label="Reconnect services"
        class="warn"
        onclick={() => ws.reconnect()}
      />
    {/if}
    <IconButton
      icon="magnifying-glass"
      label="Search"
      onclick={() => (ws.commandOpen = true)}
    />
    <AccountMenu compact />
  </div>
</header>

<nav class="tabbar" aria-label="Workspace">
  {#each sections as section (section.id)}
    {@const active = current === section.id}
    <a href={section.href} aria-current={active ? "page" : undefined}>
      <Icon
        name={section.icon}
        size={20}
        weight={active ? "fill" : "regular"}
      />
      <span>{section.label}</span>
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
    background: color-mix(in oklch, var(--bg) 92%, transparent);
    backdrop-filter: saturate(1.4) blur(12px);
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
    grid-template-columns: repeat(5, minmax(0, 1fr));
    padding: var(--space-1) var(--space-1)
      calc(var(--space-1) + env(safe-area-inset-bottom));
    border-top: 1px solid var(--line);
    background: color-mix(in oklch, var(--bg-sidebar) 94%, transparent);
    backdrop-filter: saturate(1.4) blur(12px);
  }
  .tabbar a {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 0.1875rem;
    min-height: 3rem;
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font-size: var(--text-2xs);
    font-weight: 500;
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
</style>
