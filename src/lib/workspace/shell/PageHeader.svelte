<script lang="ts">
  import type { Snippet } from "svelte";
  import { goto } from "$app/navigation";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { pageShortcut } from "../keys";
  import { getWorkspace } from "../workspace.svelte";

  /**
   * The top of every page: its name in the display serif, one line of
   * context, and the actions for the whole page. A page inside another one
   * leads with the way back. The name scrolls away; a toolbar stays.
   */
  let {
    title,
    pending = false,
    back,
    heading,
    context,
    actions,
    toolbar,
  }: {
    title: string;
    /** The name is still on its way, and a bar holds its place. */
    pending?: boolean;
    /** The page this one sits in. */
    back?: { href: string; label: string };
    /** Drawn as the name when it does more, such as switching course. */
    heading?: Snippet;
    context?: Snippet;
    actions?: Snippet;
    /** Controls that stay in reach while the page scrolls under them. */
    toolbar?: Snippet;
  } = $props();

  const ws = getWorkspace();
  let header = $state<HTMLElement>();
  /** Whether the name has gone under the top bar, so the toolbar floats. */
  let stuck = $state(false);

  $effect(() => {
    if (!toolbar || !header) return;
    const topBar = document.querySelector<HTMLElement>(".topbar");
    const observer = new IntersectionObserver(
      ([entry]) => (stuck = !entry.isIntersecting),
      { rootMargin: `-${topBar?.offsetHeight ?? 0}px 0px 0px 0px` },
    );
    observer.observe(header);
    return () => observer.disconnect();
  });

  /** The page before this one in history, where the webview can tell. */
  function previousPath(): string | undefined {
    const history = (
      window as {
        navigation?: {
          currentEntry: { index: number } | null;
          entries(): { url: string | null }[];
        };
      }
    ).navigation;
    const index = history?.currentEntry?.index ?? 0;
    const url = index > 0 ? history?.entries()[index - 1]?.url : null;
    return url ? new URL(url).pathname : undefined;
  }

  /**
   * Steps back when the page above is the one we came from, so it opens
   * where it was left and Android's back button never returns here.
   */
  function goBack(event: Event) {
    if (!back) return;
    event.preventDefault();
    if (previousPath() === back.href) history.back();
    else void goto(back.href);
  }
  function onclick(event: MouseEvent) {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    goBack(event);
  }
  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && pageShortcut(event, ws)) goBack(event);
  }
</script>

<svelte:head><title>{title} · MIA++</title></svelte:head>
<svelte:window {onkeydown} />

<header class="page-header" bind:this={header}>
  {#if back}
    <a class="back tap" href={back.href} {onclick}>
      <Icon name="arrow-left" size={18} class="nudge-back" />
      {back.label}
    </a>
  {/if}
  <div class="line">
    <div class="name">
      <h1 id="page-title" tabindex="-1">
        {#if pending}
          <span class="skeleton"></span><span class="sr-only">{title}</span>
        {:else if heading}{@render heading()}{:else}{title}{/if}
      </h1>
      {#if context}<p class="context facts">{@render context()}</p>{/if}
    </div>
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
  </div>
</header>
{#if toolbar}
  <div class="page-toolbar" class:stuck>{@render toolbar()}</div>
{/if}

<style>
  .page-header {
    display: grid;
    gap: var(--space-1);
    padding: var(--space-5) var(--page-end) var(--space-5) var(--page-edge);
    border-bottom: 1px solid var(--line);
  }
  .back {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    gap: var(--space-2);
    min-height: var(--control-sm);
    margin-inline-start: calc(var(--space-2) * -1);
    padding-inline: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    font-weight: 500;
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .back:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3) var(--space-6);
  }
  .name {
    display: flex;
    flex: 1 1 18rem;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-4);
    min-width: 0;
  }
  h1 {
    min-width: 0;
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
  }
  h1:focus {
    outline: none;
  }
  h1 > .skeleton {
    width: 14rem;
    max-width: 100%;
    height: 1em;
    margin-block: 0.1em;
  }
  .context {
    row-gap: 0;
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-base);
  }
  /* A context with nothing to say takes no line and no gap. */
  .context:empty {
    display: none;
  }
  /* Side by side where they fit; a small phone puts one under the other. */
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .page-toolbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--page-end) var(--space-4) var(--page-edge);
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }
  /* The page shows through a little as it passes under. A phone would have to
     repaint that blur on every scrolled frame, so there the bar is solid. */
  @media (min-width: 48rem) {
    .page-toolbar {
      background: color-mix(in oklab, var(--bg) 92%, transparent);
      -webkit-backdrop-filter: saturate(1.4) blur(12px);
      backdrop-filter: saturate(1.4) blur(12px);
    }
  }
  .page-header:has(+ .page-toolbar) {
    padding-bottom: var(--space-1);
    border-bottom: 0;
  }
  /* A phone already has a line under its top bar: the name stands over its
     context on the page itself, and only a toolbar that sticks draws one. */
  @media (max-width: 47.99rem) {
    .page-header {
      padding-block: var(--space-5) 0;
      border-bottom: 0;
    }
    .name {
      display: grid;
    }
    .page-toolbar {
      top: calc(var(--topbar-height) + env(safe-area-inset-top));
      padding-block: var(--space-3);
      border-bottom-color: transparent;
      transition: border-color var(--dur-1) var(--ease-out);
    }
    .page-toolbar.stuck {
      border-bottom-color: var(--line);
    }
  }
</style>
