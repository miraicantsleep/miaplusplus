<script lang="ts" module>
  export type Figure = {
    label: string;
    /** Null shows a dash: the service did not give it. */
    value: number | null;
    /** What it is out of. */
    of?: number | null;
    /** As many as the value needs, unless given. */
    decimals?: number;
    /** The page's one number, set larger than the rest. */
    main?: boolean;
    /** Draws the value toward `of`, with a note under either end. */
    meter?: {
      label: string;
      text: string;
      /** On its way to being counted, in a lighter tone that `start` names. */
      pending?: number;
      start: string;
      end: string;
    };
  };
</script>

<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CountUp from "$lib/components/ui/CountUp.svelte";
  import Meter from "$lib/components/ui/Meter.svelte";
  import { round2 } from "./record";

  /** The figures a page opens with, side by side in one panel. */
  let {
    figures,
    label,
    loading,
  }: { figures: Figure[]; label: string; loading: boolean } = $props();

  const format = (value: number, decimals?: number) =>
    decimals === undefined ? String(round2(value)) : value.toFixed(decimals);
  const places = (value: number) => format(value).split(".")[1]?.length ?? 0;
</script>

<section aria-label={label} aria-busy={loading}>
  <dl class="panel figures num">
    {#each figures as { label, value, of, decimals, main, meter } (label)}
      <div class="figure" class:main class:wide={meter}>
        <dt>{label}</dt>
        <dd class="amount">
          {#if loading}
            <strong><span class="skeleton"></span></strong>
          {:else if value == null}
            <strong class="none"
              ><span aria-hidden="true">—</span><span class="sr-only"
                >{t("Unavailable")}</span
              ></strong
            >
          {:else}
            <strong
              ><CountUp {value} decimals={decimals ?? places(value)} /></strong
            >
            {#if of != null}
              <span class="of">{t("of")} {format(of, decimals)}</span>
            {/if}
          {/if}
        </dd>
        {#if meter && (loading || meter.start || meter.end)}
          <dd class="toward">
            {#if loading}
              <span class="skeleton track"></span>
              <p><span class="skeleton"></span></p>
            {:else}
              {#if value != null && of}
                <Meter
                  {value}
                  max={of}
                  pending={meter.pending}
                  label={meter.label}
                  valueText={meter.text}
                />
              {/if}
              <p>
                <span
                  class:keyed={meter.pending &&
                    value != null &&
                    of &&
                    value < of}>{meter.start}</span
                >
                <span>{meter.end}</span>
              </p>
            {/if}
          </dd>
        {/if}
      </div>
    {/each}
  </dl>
</section>

<style>
  /* The cells share their rows, so labels and figures of different sizes
     stand on the same lines across the panel. */
  .figures {
    display: grid;
    grid-template-rows: auto auto 1fr;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    padding: 0;
  }
  .figure {
    display: grid;
    grid-row: 1 / -1;
    grid-template-rows: subgrid;
    grid-template-columns: minmax(0, 1fr);
    padding: var(--inset);
  }
  /* A meter reads better the longer it is. */
  .wide {
    grid-column-end: span 2;
  }
  .figure + .figure {
    border-inline-start: 1px solid var(--line);
  }
  dt {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  dd {
    margin: 0;
  }
  .amount {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    align-self: baseline;
    gap: 0 var(--space-2);
  }
  strong {
    font-size: var(--text-xl);
    font-weight: 600;
    line-height: 1.3;
    letter-spacing: -0.02em;
  }
  .main strong {
    font-size: var(--text-2xl);
  }
  /* One size, so the dashes of a panel with nothing in it stand level. */
  strong.none {
    color: var(--fg-faint);
    font-size: var(--text-xl);
    font-weight: 400;
  }
  .of {
    color: var(--fg-muted);
  }
  .toward {
    display: grid;
    align-content: start;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  p {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 var(--space-4);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* Names the meter's lighter part, where it has one. */
  .keyed::before {
    content: "";
    display: inline-block;
    width: 0.625rem;
    height: 0.625rem;
    margin-inline-end: var(--space-2);
    border-radius: var(--radius-2xs);
    background: var(--fg-faint);
  }
  /* A bar stands exactly where the digits will, so nothing moves. */
  :is(strong, p) > .skeleton {
    display: inline-block;
    width: 2.25em;
    height: 0.72em;
  }
  p > .skeleton {
    width: 8rem;
    margin-block: 0.39em;
  }
  .track {
    height: 0.375rem;
    border-radius: var(--radius-pill);
  }

  @media (max-width: 47.99rem) {
    .figures {
      grid-auto-flow: row;
      grid-template-rows: none;
    }
    .figure {
      grid-row: auto;
      grid-template-rows: none;
      padding-block: var(--space-5);
    }
    .wide {
      grid-column-end: auto;
    }
    .figure + .figure {
      border-top: 1px solid var(--line);
      border-inline-start: 0;
    }
  }
  @media (forced-colors: active) {
    .keyed::before {
      background: GrayText;
      forced-color-adjust: none;
    }
  }
</style>
