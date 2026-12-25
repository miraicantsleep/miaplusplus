<script lang="ts">
  /** A list on its way: rows of the real size, so nothing jumps when it
   *  arrives. */
  let {
    label,
    count = 4,
    flat = false,
    icons = false,
  }: {
    label: string;
    count?: number;
    /** Straight on the page, without a frame. */
    flat?: boolean;
    /** The rows to come lead with an icon alone. */
    icons?: boolean;
  } = $props();
  const widths = [62, 48, 70, 55];
</script>

<div class={["rows", { flat, icons }]} role="status" aria-label={label}>
  {#each { length: count } as _, index (index)}
    <div class="row">
      <span class="row-lead"><span class="skeleton mark"></span></span>
      <span class="row-main">
        <span
          class="skeleton line"
          style="width: {widths[index % widths.length]}%"
        ></span>
        <span
          class="skeleton line sub"
          style="width: {widths[(index + 2) % widths.length] / 2}%"
        ></span>
      </span>
    </div>
  {/each}
</div>

<style>
  .row-main {
    gap: var(--space-2);
  }
  .mark {
    width: 100%;
    height: 1.75rem;
  }
  .line {
    height: 1rem;
  }
  .sub {
    height: 0.8125rem;
  }
</style>
