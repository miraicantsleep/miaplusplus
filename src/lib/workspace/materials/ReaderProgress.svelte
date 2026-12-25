<script lang="ts">
  /**
   * How far down the page the reader is, as a thin line: along the lower
   * edge of the page's toolbar once that stays on screen, or along the top
   * of a page without one.
   */
  let progress = $state(0);

  function update() {
    const scrollable =
      document.documentElement.scrollHeight - window.innerHeight;
    progress =
      scrollable > 120
        ? Math.min(1, Math.max(0, window.scrollY / scrollable))
        : 0;
  }
</script>

<svelte:window onscroll={update} onresize={update} />

<span class="progress" style:transform="scaleX({progress})" aria-hidden="true"
></span>

<style>
  .progress {
    position: sticky;
    z-index: 20;
    top: 0;
    display: block;
    height: 2px;
    margin-bottom: -2px;
    background: var(--accent);
    transform-origin: left;
    pointer-events: none;
  }
  @media (max-width: 47.99rem) {
    .progress {
      top: calc(var(--topbar-height) + env(safe-area-inset-top));
    }
  }
  :global(.page-toolbar) > .progress {
    position: absolute;
    inset: auto 0 -1px;
    margin: 0;
  }
  :global(.page-toolbar:not(.stuck)) > .progress {
    visibility: hidden;
  }
  @media (forced-colors: active) {
    .progress {
      forced-color-adjust: none;
      background: Highlight;
    }
  }
</style>
