<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import {
    gradeChange,
    ipkMaximum,
    ipsSummary,
    signedGrade,
    type IpsPoint,
  } from "./record";

  /**
   * IPS by semester as straight segments between one point per semester.
   * Grades are discrete, so the line never curves through values between
   * semesters that did not happen. The y-axis is zoomed to the grades' range,
   * since a line encodes change and not magnitude. The IPK is a dashed line
   * with its name at the end.
   */
  let { points, ipk }: { points: IpsPoint[]; ipk: number | null } = $props();

  const uid = $props.id();
  const height = 240;
  /** The plot's edges, clear of the values above and the axes beside it. */
  const top = 28;
  const bottom = height - 32;
  const left = 32;
  let width = $state(640);
  const right = $derived(ipk == null ? width : width - 36);
  let active = $state<number | null>(null);

  const domain = $derived.by(() => {
    const low = Math.min(...points.map((point) => point.ips), ipk ?? 4);
    const floor = Math.max(0, Math.floor((low - 0.15) * 2) / 2);
    return { min: Math.min(floor, 3), max: ipkMaximum };
  });
  const ticks = $derived(
    Array.from(
      { length: Math.round((domain.max - domain.min) / 0.5) + 1 },
      (_, index) => domain.min + index * 0.5,
    ),
  );
  /** The first point stands in line with the names in the lists below. */
  const first = 64;
  const last = $derived(points.length - 1);
  const gap = $derived(
    (right - (width < 480 ? 18 : 32) - first) / Math.max(1, last),
  );
  const x = (index: number) =>
    points.length === 1 ? width / 2 : first + index * gap;
  const y = (ips: number) =>
    top + ((domain.max - ips) / (domain.max - domain.min)) * (bottom - top);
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
      ? `${line} L${x(last)} ${bottom} L${x(0)} ${bottom} Z`
      : "",
  );
  const summary = $derived(ipsSummary(points));
  /** Values are labelled sparingly: the latest, the best and the lowest. */
  function labelled(index: number) {
    if (index === last) return true;
    if (x(last) - x(index) < 36) return false;
    return points[index] === summary?.best || points[index] === summary?.lowest;
  }
  /** Every semester is named, or only every second or third where they stand
   *  close, counted back from the latest. */
  const step = $derived(Math.ceil(28 / gap));
  /** A dip carries its value below the point, clear of the line either side. */
  function below(index: number) {
    if (points.length < 2) return false;
    const value = points[index].ips;
    return (
      value < (points[index - 1]?.ips ?? Infinity) &&
      value < (points[index + 1]?.ips ?? Infinity)
    );
  }
  function valueY(index: number) {
    const at = y(points[index].ips);
    if (below(index)) return at + 24;
    // Close to the top line, the value stands above it instead of on it.
    return points[index].ips >= domain.max - 0.15
      ? Math.min(at - 12, y(domain.max) - 7)
      : at - 12;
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
  function versusIpk(ips: number, ipk: number) {
    const difference = gradeChange(ipk, ips);
    if (difference === 0) return t("The same as your IPK");
    return t(
      difference > 0
        ? "{difference} above your IPK"
        : "{difference} below your IPK",
      { difference: Math.abs(difference).toFixed(2) },
    );
  }
</script>

<figure class="chart">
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
      {#each ticks as tick (tick)}
        <line class="grid" x1={left} x2={right} y1={y(tick)} y2={y(tick)} />
        <text class="axis num" x="0" y={y(tick)} dy="0.35em"
          >{tick.toFixed(1)}</text
        >
      {/each}
      {#if area}<path class="area" d={area} fill={`url(#${uid}-wash)`} />{/if}
      {#if ipk != null}
        <line class="reference" x1={left} x2={right} y1={y(ipk)} y2={y(ipk)} />
        <text class="axis" x={width} y={y(ipk)} dy="0.35em" text-anchor="end"
          >{t("IPK")}</text
        >
      {/if}
      {#if active != null}
        <line
          class="crosshair"
          x1={x(active)}
          x2={x(active)}
          y1={top - 8}
          y2={bottom}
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
            r={active === index ? 6.5 : 5}
          />
          {#if labelled(index) && active !== index}
            <text
              class="value num"
              x={x(index)}
              y={valueY(index)}
              text-anchor="middle">{point.ips.toFixed(2)}</text
            >
          {/if}
          {#if (last - index) % step === 0}
            <text
              class="term num"
              class:on={active === index}
              x={x(index)}
              y={height - 6}
              text-anchor="middle">S{point.term}</text
            >
          {/if}
        </g>
      {/each}
    </svg>
    <!-- Each semester owns the full-height column around it, so the pointer
         only has to be nearest, not on the point. -->
    <div class="hits">
      {#each points as point, index (point.term)}
        <button
          type="button"
          style:left={`${x(index)}px`}
          style:width={`${points.length > 1 ? gap : 64}px`}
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
        class:under={y(point.ips) < 80}
        style:--x={`${x(active)}px`}
        style:--width={`${width}px`}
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
                size={16}
              />{signedGrade(delta)}</span
            >
          {/if}
        </span>
        {#if ipk != null}<span class="tip-meta"
            >{versusIpk(point.ips, ipk)}</span
          >{/if}
      </div>
    {/if}
  </div>
  <table class="sr-only">
    <caption
      >{t("IPS by semester")}{ipk != null
        ? t(", with an IPK of {value1}", { value1: ipk.toFixed(2) })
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
    position: relative;
    margin: 0;
  }
  .plot {
    position: relative;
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
    stroke-width: 1.5;
    stroke-dasharray: 6 4;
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
    stroke: var(--surface);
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
    font-size: var(--text-xs);
    font-weight: 600;
    paint-order: stroke;
    stroke: var(--surface);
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
    /* Centred on its point, as far as the edges of the plot let it. */
    --shift: clamp(-1 * var(--x), -50%, var(--width) - var(--x) - 100%);
    position: absolute;
    left: var(--x);
    z-index: 5;
    display: grid;
    gap: var(--space-0-5);
    min-width: 6.5rem;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--primary);
    color: var(--primary-on);
    box-shadow: var(--shadow-popover);
    font-size: var(--text-xs);
    line-height: 1.3;
    white-space: nowrap;
    pointer-events: none;
    translate: var(--shift) calc(-100% - var(--space-3));
    animation: pop-in var(--dur-2) var(--ease-out);
  }
  .tip.under {
    translate: var(--shift) var(--space-3);
  }
  .tip-meta {
    color: color-mix(in oklab, var(--primary-on) 72%, transparent);
    font-size: var(--text-2xs);
  }
  .tip-value {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
  }
  .tip-value strong {
    font-size: var(--text-md);
    font-weight: 600;
  }
  .tip-delta {
    display: inline-flex;
    align-items: center;
    gap: var(--space-0-5);
    font-weight: 500;
  }
  @media (forced-colors: active) {
    .line {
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
