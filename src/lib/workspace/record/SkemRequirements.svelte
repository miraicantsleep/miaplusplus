<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import { slide } from "svelte/transition";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import type { SkemRequirement } from "../data";

  /**
   * What Kemahasiswaan asks of SKEM before graduating ("Status Kelulusan
   * SKEM Anda"), with whatever is missing first. While something is, the
   * requirements already met fold behind one row.
   */
  let { requirements }: { requirements: SkemRequirement[] } = $props();

  const missing = $derived(requirements.filter((item) => !item.met));
  const met = $derived(requirements.filter((item) => item.met));
  let open = $state(false);
</script>

{#snippet mark(done: boolean)}
  <span class="row-lead" class:done>
    <Icon
      name={done ? "check-circle" : "circle"}
      weight={done ? "fill" : "regular"}
      size={26}
    />
  </span>
{/snippet}

{#snippet row(item: SkemRequirement)}
  <li>
    <div class="row">
      {@render mark(item.met)}
      <!-- Kemahasiswaan words these in Indonesian. -->
      <span class="row-main" lang={locale.language === "en" ? "id" : undefined}>
        <span class="row-title">{item.label}</span>
        {#if item.hint}<span class="row-sub">{item.hint}</span>{/if}
      </span>
      <span class="sr-only">{item.met ? t("Done") : t("Not yet")}</span>
    </div>
  </li>
{/snippet}

<section class="section" aria-labelledby="requirements-title">
  <header class="section-head">
    <h2 id="requirements-title">{t("Graduation requirements")}</h2>
    <span class="end num"
      >{t("{met} of {total} met", {
        met: met.length,
        total: requirements.length,
      })}</span
    >
  </header>
  <ul class="rows icons">
    {#each missing as item (item)}{@render row(item)}{/each}
    {#if missing.length && met.length}
      <li>
        <button
          type="button"
          class="row"
          aria-expanded={open}
          onclick={() => (open = !open)}
        >
          {@render mark(true)}
          <span class="row-main">
            <span class="row-title num"
              >{t(
                met.length === 1
                  ? "{count} requirement met"
                  : "{count} requirements met",
                { count: met.length },
              )}
              <Icon name="caret-down" size={18} class="caret" /></span
            >
          </span>
        </button>
        {#if open}
          <ul
            transition:slide={{
              duration: prefersReducedMotion.current ? 0 : 180,
            }}
          >
            {#each met as item (item)}{@render row(item)}{/each}
          </ul>
        {/if}
      </li>
    {:else}
      {#each met as item (item)}{@render row(item)}{/each}
    {/if}
  </ul>
  <p>{t("Counts submitted SKEM portfolios only.")}</p>
</section>

<style>
  p {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .done {
    color: var(--success);
  }
  ul ul {
    border-top: 1px solid var(--line);
  }
</style>
