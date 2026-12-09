<script lang="ts" generics="T extends string">
  import Icon, { type IconName } from "./Icon.svelte";

  /**
   * Single-choice switch (view, filter) with a sliding selection indicator.
   * Arrow keys move the choice, as a radio group does.
   */
  let {
    value = $bindable(),
    options,
    label,
    size = "md",
    variant = "pill",
    onchange,
  }: {
    value: T;
    options: readonly {
      value: T;
      label: string;
      icon?: IconName;
      count?: number | null;
      keys?: string;
    }[];
    label: string;
    size?: "sm" | "md";
    /** pill: filled track; tabs: underline under the current choice. */
    variant?: "pill" | "tabs";
    onchange?: (value: T) => void;
  } = $props();

  let buttons = $state<HTMLButtonElement[]>([]);
  let track = $state<HTMLDivElement>();
  let indicator = $state({ x: 0, width: 0, ready: false });
  let animated = $state(false);

  function measure() {
    const index = options.findIndex((option) => option.value === value);
    const button = buttons[index];
    if (!button || !track) return;
    const trackRect = track.getBoundingClientRect();
    const buttonRect = button.getBoundingClientRect();
    if (buttonRect.width === 0) return;
    indicator = {
      x: buttonRect.left - trackRect.left,
      width: buttonRect.width,
      ready: true,
    };
  }

  $effect(() => {
    void value;
    void options
      .map((option) => `${option.value}:${option.label}:${option.count ?? ""}`)
      .join("|");
    measure();
    const id = requestAnimationFrame(() => {
      measure();
      animated = true;
    });
    return () => cancelAnimationFrame(id);
  });

  $effect(() => {
    if (!track) return;
    const observer = new ResizeObserver(measure);
    observer.observe(track);
    for (const button of buttons) if (button) observer.observe(button);
    let active = true;
    document.fonts?.ready.then(() => {
      if (active) measure();
    });
    return () => {
      active = false;
      observer.disconnect();
    };
  });

  function choose(next: T) {
    if (next === value) return;
    value = next;
    onchange?.(next);
  }

  function keydown(event: KeyboardEvent, index: number) {
    const step =
      event.key === "ArrowRight" || event.key === "ArrowDown"
        ? 1
        : event.key === "ArrowLeft" || event.key === "ArrowUp"
          ? -1
          : 0;
    if (!step) return;
    event.preventDefault();
    const next = (index + step + options.length) % options.length;
    choose(options[next].value);
    buttons[next]?.focus();
  }
</script>

<div
  bind:this={track}
  class={["segmented", size, variant]}
  role="radiogroup"
  aria-label={label}
>
  <span
    class="indicator"
    class:ready={indicator.ready}
    class:animated
    style:transform={`translateX(${indicator.x}px)`}
    style:width={`${indicator.width}px`}
    aria-hidden="true"
  ></span>
  {#each options as option, index (option.value)}
    {@const checked = option.value === value}
    <button
      bind:this={buttons[index]}
      type="button"
      role="radio"
      aria-checked={checked}
      tabindex={checked ? 0 : -1}
      title={option.keys ? `${option.label} (${option.keys})` : undefined}
      onclick={() => choose(option.value)}
      onkeydown={(event) => keydown(event, index)}
    >
      {#if option.icon}<Icon name={option.icon} size={14} />{/if}
      <span>{option.label}</span>
      {#if option.count != null}<span class="count num">{option.count}</span
        >{/if}
    </button>
  {/each}
</div>

<style>
  .segmented {
    position: relative;
    display: inline-flex;
    align-items: stretch;
    isolation: isolate;
    max-width: 100%;
  }
  .pill {
    gap: 0.125rem;
    padding: 0.1875rem;
    border-radius: var(--radius-md);
    background: var(--hover);
  }
  .tabs {
    gap: var(--space-4);
    border-bottom: 1px solid var(--line);
  }
  .indicator {
    position: absolute;
    z-index: -1;
    left: 0;
    opacity: 0;
  }
  .indicator.animated {
    transition:
      transform var(--dur-2) var(--ease-out),
      width var(--dur-2) var(--ease-out);
  }
  .indicator.ready {
    opacity: 1;
  }
  .pill .indicator {
    top: 0.1875rem;
    bottom: 0.1875rem;
    border-radius: var(--radius-sm);
    background: var(--surface);
    box-shadow:
      var(--shadow-xs),
      0 0 0 1px var(--line);
  }
  .tabs .indicator {
    bottom: -1px;
    height: 2px;
    border-radius: var(--radius-2xs);
    background: var(--fg);
  }
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1-5);
    border: 0;
    background: transparent;
    color: var(--fg-muted);
    font: 500 var(--text-sm) / 1 var(--font-sans);
    white-space: nowrap;
    transition: color var(--dur-1) var(--ease-out);
  }
  button:hover,
  button[aria-checked="true"] {
    color: var(--fg);
  }
  .pill button {
    height: 1.625rem;
    padding-inline: var(--space-2-5, 0.625rem);
    border-radius: var(--radius-sm);
  }
  .pill.sm button {
    height: 1.375rem;
    padding-inline: var(--space-2);
    font-size: var(--text-xs);
  }
  .tabs button {
    height: 2.25rem;
    padding: 0;
  }
  .count {
    display: inline-grid;
    place-items: center;
    min-width: 1.125rem;
    height: 1.125rem;
    padding: 0 0.3125rem;
    border-radius: var(--radius-xs);
    background: var(--hover);
    color: var(--fg-muted);
    font-size: var(--text-2xs);
    line-height: 1;
  }
  .pill .count {
    height: auto;
    min-width: 0;
    background: transparent;
    padding: 0;
  }
  button:focus-visible {
    outline-offset: 0;
  }
  @media (pointer: coarse) {
    .pill button,
    .pill.sm button {
      min-height: var(--target-touch);
      height: auto;
    }
  }
  @media (forced-colors: active) {
    button[aria-checked="true"] {
      outline: 2px solid Highlight;
    }
  }
</style>
