<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import type { Snippet } from "svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { gradeChange, signedGrade, type IpsPoint } from "./record";

  /**
   * IPS by semester as straight segments between one point per semester.
   * Grades are discrete, so the line never curves through values between
   * semesters that did not happen. The y-axis is zoomed to the grades' range
   * (a line encodes change, not magnitude) and says so. The full chart also
   * marks the IPK with a dashed reference line.
   */
  let {
    points,
    ipk = null,
    title,
    footer,
    height = 160,
    compact = false,
  }: {
    points: IpsPoint[];
    /** Cumulative IPK, drawn as a dashed reference on the full chart. */
    ipk?: number | null;
    /** Set beside the legend above the full chart; the legend shows without it. */
    title?: string;
    /** Rendered between the plot and the axis note. */
    footer?: Snippet;
    height?: number;
    compact?: boolean;
  } = $props();

  const uid = $props.id();
  let width = $state(320);
  let active = $state<number | null>(null);

  const reference = $derived(compact ? null : ipk);
  const pad = $derived({
    top: compact ? 18 : 24,
    right: compact ? 10 : 16,
    bottom: compact ? 20 : 26,
    left: compact ? 10 : 34,
  });
  const domain = $derived.by(() => {
    const low = Math.min(...points.map((point) => point.ips), reference ?? 4);
    const floor = Math.max(0, Math.floor((low - 0.15) * 2) / 2);
    return { min: Math.min(floor, 3), max: 4 };
  });
  const ticks = $derived(
    Array.from(
      { length: Math.round((domain.max - domain.min) / 0.5) + 1 },
      (_, index) => domain.min + index * 0.5,
    ),
  );
  /** Points sit inside the plot, clear of the axis labels. */
  const inset = $derived(compact ? 8 : 18);
  const last = $derived(points.length - 1);
  const x = (index: number) =>
    points.length === 1
      ? width / 2
      : pad.left +
        inset +
        (index / last) * (width - pad.left - pad.right - inset * 2);
  const y = (ips: number) =>
    pad.top +
    ((domain.max - ips) / (domain.max - domain.min)) *
      (height - pad.top - pad.bottom);
  const floorY = $derived(height - pad.bottom);
  const line = $derived(
    points
      .map((point, index) => `${index ? "L" : "M"}${x(index)} ${y(point.ips)}`)
      .join(" "),
  );
  /** Changes only when the grades do, so a resize never replays the draw. */
  const dataKey = $derived(
    points.map((point) => `${point.term}:${point.ips}`).join("|"),
  );
  /** A wash under the line that fades out before the axis. */
  const area = $derived(
    points.length > 1
      ? `${line} L${x(last)} ${floorY} L${x(0)} ${floorY} Z`
      : "",
  );
  const extremes = $derived.by(() => {
    let best = 0;
    let lowest = 0;
    points.forEach((point, index) => {
      if (point.ips >= points[best].ips) best = index;
      if (point.ips < points[lowest].ips) lowest = index;
    });
    return { best, lowest };
  });
  /** Values are labelled sparingly: the latest, the best and the lowest. */
  function labelled(index: number) {
    if (index === last) return true;
    if (Math.abs(x(index) - x(last)) < 30) return false;
    return index === extremes.best || (!compact && index === extremes.lowest);
  }
  /** A dip carries its value below the point, clear of the line either side. */
  function below(index: number) {
    if (points.length < 2) return false;
    const value = points[index].ips;
    return (
      value < (points[index - 1]?.ips ?? Infinity) &&
      value < (points[index + 1]?.ips ?? Infinity)
    );
  }
  const change = (index: number) =>
    index > 0 ? gradeChange(points[index - 1].ips, points[index].ips) : null;
  function describe(index: number) {
    const point = points[index];
    const delta = change(index);
    const text = t("Semester {value1}, IPS {value2}", {
      value1: point.term,
      value2: point.ips.toFixed(2),
    });
    if (delta == null) return text;
    const before = points[index - 1].term;
    return delta === 0
      ? t("{text}, the same as semester {before}", { text, before })
      : t(
          delta > 0
            ? "{text}, up {change} from semester {before}"
            : "{text}, down {change} from semester {before}",
          { text, change: Math.abs(delta).toFixed(2), before },
        );
  }
  function versusIpk(ips: number) {
    if (reference == null) return "";
    const difference = gradeChange(reference, ips);
    if (difference === 0) return t("The same as your IPK");
    return t("{value1} {value2} your IPK", {
      value1: Math.abs(difference).toFixed(2),
      value2: difference > 0 ? "above" : "below",
    });
  }
  /** Each semester owns the full-height column around it, so the pointer
   *  only has to be nearest, not on the point. */
  const column = $derived(points.length > 1 ? Math.max(32, x(1) - x(0)) : 64);
</script>

<figure class="chart" class:compact>
  {#if !compact}
    <figcaption class="head">
      {#if title}<span class="title">{title}</span>{/if}
      <span class="legend">
        <span class="key"
          ><svg width="16" height="8" aria-hidden="true"
            ><line class="key-line" x1="1" x2="15" y1="4" y2="4" /></svg
          >{t("IPS")}</span
        >
        {#if reference != null}
          <span class="key"
            ><svg width="16" height="8" aria-hidden="true"
              ><line class="key-reference" x1="1" x2="15" y1="4" y2="4" /></svg
            >{t("IPK")}</span
          >
        {/if}
      </span>
    </figcaption>
  {/if}
  <div class="plot" bind:clientWidth={width}>
    <svg
      width="100%"
      {height}
      viewBox={`0 0 ${width} ${height}`}
      aria-hidden="true"
    >
      <defs>
        <linearGradient id={`${uid}-wash`} x1="0" y1="0" x2="0" y2="1">
          <stop class="wash-top" offset="0" />
          <stop class="wash-bottom" offset="1" />
        </linearGradient>
      </defs>
      {#if !compact}
        {#each ticks as tick (tick)}
          <line
            class="grid"
            x1={pad.left}
            x2={width - pad.right}
            y1={y(tick)}
            y2={y(tick)}
          />
          <text class="axis num" x={pad.left - 8} y={y(tick)} dy="0.32em"
            >{tick.toFixed(1)}</text
          >
        {/each}
      {:else}
        <line
          class="grid"
          x1={pad.left}
          x2={width - pad.right}
          y1={y(4)}
          y2={y(4)}
        />
      {/if}
      {#if area}<path class="area" d={area} fill={`url(#${uid}-wash)`} />{/if}
      {#if reference != null}
        <line
          class="reference"
          x1={pad.left}
          x2={width - pad.right}
          y1={y(reference)}
          y2={y(reference)}
        />
      {/if}
      {#if active != null}
        <line
          class="crosshair"
          x1={x(active)}
          x2={x(active)}
          y1={pad.top - 8}
          y2={floorY}
        />
      {/if}
      {#if points.length > 1}
        {#key dataKey}<path class="line" pathLength="1" d={line} />{/key}
      {/if}
      {#each points as point, index (point.term)}
        <g
          class="point"
          class:latest={index === last}
          class:active={active === index}
          style:--d={`${40 + (index / Math.max(1, last)) * 220}ms`}
        >
          <circle
            cx={x(index)}
            cy={y(point.ips)}
            r={active === index ? 5.5 : compact ? 3.5 : 4}
          />
          {#if labelled(index) && active !== index}
            <text
              class="value num"
              x={x(index)}
              y={below(index)
                ? y(point.ips) + 17
                : point.ips >= domain.max - 0.15
                  ? Math.min(y(point.ips) - 10, y(domain.max) - 6)
                  : y(point.ips) - 10}
              text-anchor="middle">{point.ips.toFixed(2)}</text
            >
          {/if}
          <text
            class="term num"
            class:on={active === index}
            x={x(index)}
            y={height - 6}
            text-anchor="middle">S{point.term}</text
          >
        </g>
      {/each}
    </svg>
    <div class="hits">
      {#each points as point, index (point.term)}
        <button
          type="button"
          style:left={`${x(index)}px`}
          style:width={`${column}px`}
          aria-label={describe(index)}
          onpointerenter={() => (active = index)}
          onpointerleave={() => (active = null)}
          onfocus={() => (active = index)}
          onblur={() => (active = null)}
        ></button>
      {/each}
    </div>
    {#if active != null}
      {@const point = points[active]}
      {@const delta = change(active)}
      <div
        class="tip"
        class:flip={y(point.ips) < 72}
        class:start={active === 0 && last > 0}
        class:end={active === last && last > 0}
        style:left={`${x(active)}px`}
        style:top={`${y(point.ips)}px`}
        aria-hidden="true"
      >
        <span class="tip-meta">{t("Semester")} {point.term}</span>
        <span class="tip-value">
          <strong class="num">{point.ips.toFixed(2)}</strong>
          {#if delta != null}
            <span class="tip-delta num"
              ><Icon
                name={delta > 0
                  ? "arrow-up"
                  : delta < 0
                    ? "arrow-down"
                    : "minus"}
                size={12}
              />{signedGrade(delta)}</span
            >
          {/if}
        </span>
        {#if reference != null}<span class="tip-meta"
            >{versusIpk(point.ips)}</span
          >{/if}
      </div>
    {/if}
  </div>
  {@render footer?.()}
  <table class="sr-only">
    <caption
      >{t("IPS by semester")}{reference != null
        ? t(", with an IPK of {value1}", { value1: reference.toFixed(2) })
        : ""}</caption
    >
    <thead
      ><tr
        ><th scope="col">{t("Semester")}</th><th scope="col">{t("IPS")}</th><th
          scope="col">{t("Change")}</th
        ></tr
      ></thead
    >
    <tbody>
      {#each points as point, index (point.term)}
        {@const delta = change(index)}
        <tr
          ><th scope="row">{point.term}</th><td>{point.ips.toFixed(2)}</td><td
            >{delta == null ? "—" : signedGrade(delta)}</td
          ></tr
        >
      {/each}
    </tbody>
  </table>
</figure>

<style>
  .chart {
    display: grid;
    gap: var(--space-2);
    margin: 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
  }
  .title {
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .legend {
    display: inline-flex;
    margin-inline-start: auto;
    flex-wrap: wrap;
    gap: var(--space-3);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .key {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
  }
  .key-line {
    stroke: var(--fg);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .key-reference {
    stroke: var(--fg-muted);
    stroke-width: 1.25;
    stroke-dasharray: 3 3;
  }
  .plot {
    position: relative;
    width: 100%;
    min-width: 0;
  }
  svg {
    display: block;
    overflow: visible;
  }
  .grid {
    stroke: var(--line);
    stroke-width: 1;
  }
  .axis,
  .term {
    fill: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .axis {
    text-anchor: end;
  }
  .term.on {
    fill: var(--fg);
    font-weight: 600;
  }
  /* The wash arrives once the line has drawn, then holds still. */
  .wash-top {
    stop-color: var(--fg);
    stop-opacity: 0.1;
  }
  .wash-bottom {
    stop-color: var(--fg);
    stop-opacity: 0;
  }
  .area {
    animation: overlay-in var(--dur-3) var(--ease-out) 120ms both;
  }
  .reference {
    stroke: var(--fg-muted);
    stroke-width: 1.25;
    stroke-dasharray: 3 4;
    animation: overlay-in var(--dur-3) var(--ease-out) 160ms both;
  }
  .crosshair {
    stroke: var(--line-strong);
    stroke-width: 1;
  }
  /* The line draws left to right; each semester lands as it is reached. */
  .line {
    stroke-dasharray: 1;
    /* Draws with the points; under reduced motion it fades in with them. */
    animation:
      draw calc(var(--dur-3) * 1.5) var(--ease-out) 20ms both,
      overlay-in var(--dur-2) var(--ease-out) 20ms both;
    fill: none;
    stroke: var(--fg);
    stroke-width: 2;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .point {
    transform-box: fill-box;
    transform-origin: center;
    animation: drop-in var(--dur-3) var(--ease-out) var(--d, 0ms) both;
  }
  @media (prefers-reduced-motion: reduce) {
    .area,
    .reference,
    .line,
    .point {
      animation-duration: var(--dur-1);
    }
  }
  /* A ring in the surface colour keeps each point clear of the line. */
  circle {
    fill: var(--fg);
    stroke: var(--chart-ring, var(--surface));
    stroke-width: 2.5;
    paint-order: stroke;
    transition: r var(--dur-1) var(--ease-out);
  }
  .latest circle,
  .active circle {
    fill: var(--accent);
  }
  .value {
    fill: var(--fg);
    font-size: var(--text-2xs);
    font-weight: 600;
    paint-order: stroke;
    stroke: var(--chart-ring, var(--surface));
    stroke-width: 4px;
    stroke-linejoin: round;
  }
  .hits button {
    position: absolute;
    top: 0;
    bottom: 0;
    padding: 0;
    translate: -50% 0;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .hits button:focus-visible {
    outline-offset: -2px;
    border-radius: var(--radius-xs);
  }
  .tip {
    position: absolute;
    z-index: 5;
    display: grid;
    gap: 0.125rem;
    min-width: 6.5rem;
    padding: var(--space-1-5) var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--primary);
    color: var(--primary-on);
    box-shadow: var(--shadow-popover);
    font-size: var(--text-xs);
    line-height: 1.3;
    white-space: nowrap;
    pointer-events: none;
    translate: -50% calc(-100% - 0.75rem);
    animation: pop-in var(--dur-2) var(--ease-out);
  }
  .tip.start {
    translate: -0.875rem calc(-100% - 0.75rem);
  }
  .tip.end {
    translate: calc(-100% + 0.875rem) calc(-100% - 0.75rem);
  }
  .tip.flip {
    translate: -50% 0.875rem;
  }
  .tip.flip.start {
    translate: -0.875rem 0.875rem;
  }
  .tip.flip.end {
    translate: calc(-100% + 0.875rem) 0.875rem;
  }
  .tip-meta {
    color: color-mix(in oklch, var(--primary-on) 72%, transparent);
    font-size: var(--text-2xs);
  }
  .tip-value {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
  }
  .tip-value strong {
    font-size: var(--text-base);
    font-weight: 600;
  }
  .tip-delta {
    display: inline-flex;
    align-items: center;
    gap: 0.125rem;
    font-weight: 500;
  }
  @media (forced-colors: active) {
    .line,
    .key-line {
      stroke: CanvasText;
    }
    .area {
      display: none;
    }
    .tip {
      border: 1px solid CanvasText;
    }
  }
</style>
