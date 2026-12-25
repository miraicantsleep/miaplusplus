<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { page } from "$app/state";
  import Brand from "$lib/components/Brand.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import { getWorkspace, sections } from "../workspace.svelte";
  import AccountMenu from "./AccountMenu.svelte";
  import SyncButton from "./SyncButton.svelte";

  /** Phone chrome: a slim top bar and a bottom tab bar for the workspace places. */
  const ws = getWorkspace();
  const dueThisWeek = $derived(ws.dueThisWeek);
  const current = $derived(
    sections.find((section) => page.url.pathname.startsWith(section.href))?.id,
  );
</script>

<header class="topbar">
  <a href="/dashboard" class="brand" aria-label={t("MIA++, go to Today")}
    ><Brand />{#if ws.demo}<span class="sample">{t("Sample data")}</span
      >{/if}</a
  >
  <div class="tools">
    {#if !ws.demo && ws.hasAccount}<SyncButton />{/if}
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
          size={24}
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
    height: calc(var(--topbar-height) + env(safe-area-inset-top));
    padding: env(safe-area-inset-top) var(--space-3) 0 var(--space-4);
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }
  /* A flex box, not a line box: an inline line would sit the mark on the
     text baseline, a few pixels above the search and account buttons. */
  .brand {
    display: flex;
    align-items: center;
    min-height: var(--target-touch);
    gap: var(--space-3);
    padding-inline-end: var(--space-2);
    border-radius: var(--radius-sm);
  }
  .sample {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .tabbar {
    position: fixed;
    inset: auto 0 0;
    z-index: 30;
    display: grid;
    /* As wide as its word and an equal share of the rest, so the words keep
       even gaps also when large text leaves little. */
    grid-auto-columns: auto;
    grid-auto-flow: column;
    padding: var(--space-1) var(--space-1)
      calc(var(--space-1) + env(safe-area-inset-bottom));
    border-top: 1px solid var(--line);
    background: var(--bg-sidebar);
  }
  .tabbar a {
    position: relative;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 0.25rem;
    min-height: calc(var(--tabbar-height) - var(--space-2));
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    /* 11px, so that six words keep apart on the narrowest phones. */
    font-size: 0.6875rem;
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
    width: 2rem;
    height: 3px;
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
    top: -0.375rem;
    right: -0.75rem;
    min-width: 1.1875rem;
    height: 1.1875rem;
    padding: 0 0.25rem;
    font-size: var(--text-3xs);
    box-shadow:
      inset 0 0 0 1px var(--line),
      0 0 0 2px var(--bg-sidebar);
  }
  /* Six labels share 320px: each clips rather than running into the next. */
  .tabbar span:not(.tab-icon):not(.count) {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
