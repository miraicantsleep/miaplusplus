<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { goto, pushState } from "$app/navigation";
  import { page } from "$app/state";
  import { prefersReducedMotion } from "svelte/motion";
  import { MediaQuery } from "svelte/reactivity";
  import { fly } from "svelte/transition";
  import { untrack } from "svelte";
  import { android } from "$lib/platform";
  import { isTyping } from "$lib/workspace/keys";
  import CommandMenu from "$lib/workspace/shell/CommandMenu.svelte";
  import EventSheet from "$lib/workspace/shell/EventSheet.svelte";
  import CheckInDialog from "$lib/workspace/presensi/CheckInDialog.svelte";
  import LogoutDialog from "$lib/workspace/shell/LogoutDialog.svelte";
  import MobileNav from "$lib/workspace/shell/MobileNav.svelte";
  import ShortcutsDialog from "$lib/workspace/shell/ShortcutsDialog.svelte";
  import Sidebar from "$lib/workspace/shell/Sidebar.svelte";
  import PhoneCalendarDialog from "$lib/workspace/calendar/PhoneCalendarDialog.svelte";
  import StartupDialog from "$lib/workspace/shell/StartupDialog.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import {
    Workspace,
    sections,
    setWorkspace,
  } from "$lib/workspace/workspace.svelte";

  let { children } = $props();
  const ws = setWorkspace(new Workspace());
  ws.start();

  const tablet = new MediaQuery("(min-width: 48rem) and (max-width: 63.99rem)");
  $effect(() => {
    ws.railOnly = tablet.current;
  });

  let leader: number | undefined;

  // Android's back button closes an open sheet or dialog before it leaves
  // the page: opening one adds a shallow history entry that back removes.
  let pushed = false;
  $effect(() => {
    if (!android) return;
    const open = ws.overlayOpen;
    const marked = !!page.state.overlay;
    untrack(() => {
      if (open && !marked) {
        if (pushed) {
          ws.closeOverlay();
          pushed = false;
        } else {
          pushState("", { overlay: true });
          pushed = true;
        }
      } else if (!open && marked) {
        // This also undoes a page that is already on its way, so go to one
        // only after the overlay has closed.
        history.back();
      } else if (!open) pushed = false;
    });
  });

  function onkeydown(event: KeyboardEvent) {
    if (!ws.ready || event.defaultPrevented || event.repeat) return;
    const key = event.key.toLowerCase();
    if ((event.ctrlKey || event.metaKey) && !event.altKey && key === "k") {
      event.preventDefault();
      if (ws.commandOpen || !ws.overlayOpen) ws.commandOpen = !ws.commandOpen;
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (ws.overlayOpen || isTyping(event)) return;

    if (leader !== undefined) {
      window.clearTimeout(leader);
      leader = undefined;
      ws.keyLeader = false;
      // The key after G belongs to the go-to shortcut, matched or not.
      event.preventDefault();
      const section = sections.find((item) => item.key.toLowerCase() === key);
      if (section) void goto(section.href);
      return;
    }
    if (key === "g") {
      ws.keyLeader = true;
      leader = window.setTimeout(() => {
        leader = undefined;
        ws.keyLeader = false;
      }, 1200);
      return;
    }
    if (event.key === "?") {
      event.preventDefault();
      ws.shortcutsOpen = true;
    } else if (event.key === "[" && !ws.railOnly) {
      event.preventDefault();
      ws.toggleSidebar();
    }
  }
</script>

<svelte:window {onkeydown} />

<a class="skip" href="#main">{t("Skip to content")}</a>

<div class="app">
  <Sidebar />
  <div class="column">
    <MobileNav />
    <main id="main" tabindex="-1" aria-busy={!ws.ready}>
      {#if ws.ready}
        {#key page.url.pathname}
          <div
            class="page"
            in:fly={{ y: prefersReducedMotion.current ? 0 : 6, duration: 220 }}
          >
            {@render children()}
          </div>
        {/key}
      {:else}
        <div class="waiting" role="status">
          <Spinner size={28} />
          <p>
            {ws.auth.status.state === "signing_in"
              ? t("Finishing sign-in…")
              : t("Opening your workspace…")}
          </p>
        </div>
      {/if}
    </main>
  </div>
</div>

<CommandMenu />
<ShortcutsDialog />
<EventSheet />
<CheckInDialog />
<StartupDialog />
<PhoneCalendarDialog />
<LogoutDialog />

<style>
  .app {
    display: flex;
    min-height: 100dvh;
  }
  .column {
    flex: 1;
    min-width: 0;
  }
  main {
    min-height: 100dvh;
  }
  main:focus {
    outline: none;
  }
  /* A page starts beside the sidebar and is at most --page-width wide. Its
     header, toolbar and body all pad by --page-edge and --page-end, so their
     backgrounds still reach the window's edges. */
  .page {
    --page-edge: var(--page-gutter);
    --page-end: max(var(--page-gutter), calc(100% - var(--page-width)));
    min-height: 100%;
    padding-bottom: var(--space-16);
  }
  .waiting {
    display: grid;
    place-items: center;
    align-content: center;
    gap: var(--space-3);
    min-height: 70dvh;
    color: var(--fg-muted);
    font-size: var(--text-base);
  }
  .skip {
    position: fixed;
    z-index: 100;
    top: var(--space-2);
    left: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--primary);
    color: var(--primary-on);
    font-size: var(--text-sm);
    transform: translateY(-200%);
  }
  .skip:focus {
    transform: none;
  }
  .app > :global(.sidebar) {
    flex: none;
  }
  .column > :global(.topbar),
  .column > :global(.tabbar) {
    display: none;
  }
  @media (max-width: 47.99rem) {
    .app > :global(.sidebar) {
      display: none;
    }
    .column > :global(.topbar) {
      display: flex;
    }
    .column > :global(.tabbar) {
      display: grid;
    }
    main {
      min-height: calc(100dvh - var(--topbar-height));
    }
    .page {
      padding-bottom: calc(var(--tabbar-height) + var(--space-10));
    }
  }
</style>
