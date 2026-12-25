<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Meter from "$lib/components/ui/Meter.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import { skemStatuses } from "../data";
  import { getWorkspace } from "../workspace.svelte";
  import { round2 } from "./record";
  import { applicationNeed, creditProgress, skemSource } from "./skem";
  import { creditsToGo } from "./summary";

  /** SKEM in short: the credits toward the target, the applications that wait
   *  for the student, and what is still missing before graduation. */
  const ws = getWorkspace();

  const source = $derived(skemSource(ws));
  const skem = $derived(source.data);
  const credits = $derived(creditProgress(skem));
  const requirements = $derived(skem?.requirements ?? []);
  const missing = $derived(requirements.filter((item) => !item.met));
  const waiting = $derived(
    (skem?.semesters ?? []).flatMap((item) => {
      const need = applicationNeed(item, skem?.currentSemester);
      return need ? [{ item, need }] : [];
    }),
  );
  /** Five rows, and how many more there are; a sixth is simply shown. */
  const all = $derived(waiting.length + missing.length);
  const rows = $derived(all > 6 ? 5 : all);
  const applications = $derived(waiting.slice(0, rows));
  const needs = $derived(missing.slice(0, rows - applications.length));
</script>

<section class="section" aria-labelledby="skem-title">
  <header class="section-head">
    <h2 id="skem-title">SKEM</h2>
    <a class="more" href="/record/skem"
      >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
    >
  </header>
  {#if source.loading}
    <RowSkeletons icons label={t("Loading SKEM")} count={3} />
  {:else if !skem}
    <div class="rows">
      <p class="strip">{t("SKEM is unavailable")}</p>
    </div>
  {:else}
    <div class="rows icons">
      <div class="credits num">
        <p class="amount">
          <span class="sr-only">{t("SKEM credits")}</span>
          {#if skem.credits == null}
            <strong class="none"
              ><span aria-hidden="true">—</span><span class="sr-only"
                >{t("Unavailable")}</span
              ></strong
            >
          {:else}
            <strong>{round2(skem.credits)}</strong>
          {/if}
          {#if skem.target}
            <span
              >{t("of {target} credits", { target: round2(skem.target) })}</span
            >
          {/if}
        </p>
        {#if credits && skem.credits != null && skem.target}
          <Meter
            value={skem.credits}
            max={skem.target}
            label={t("SKEM credits")}
            valueText={t("{credits} of {target} credits", {
              credits: skem.credits,
              target: skem.target,
            })}
          />
        {/if}
        {#if skem.complete || credits || skem.ipk != null}
          <p class="notes">
            {#if skem.complete}
              <span class="complete"
                ><Icon name="seal-check" size={18} />{t(
                  "Requirement complete",
                )}</span
              >
            {:else if credits}
              <span>{creditsToGo(credits.left)}</span>
            {/if}
            {#if skem.ipk != null}
              <span>{t("IPK SKEM")} <b>{skem.ipk.toFixed(2)}</b></span>
            {/if}
          </p>
        {/if}
      </div>
      {#if applications.length || needs.length}
        <ul>
          {#each applications as { item, need } (item.semester)}
            <li>
              <a class="row" href="/record/skem">
                <span class={["row-lead", need]}
                  ><Icon name="warning-circle" size={26} /></span
                >
                <span class="row-main">
                  <span class="row-title num"
                    >{t("Semester {count} application", {
                      count: item.semester,
                    })}</span
                  >
                  <span class={["row-sub", need]}
                    >{t(skemStatuses[item.status])}</span
                  >
                </span>
                <Icon name="caret-right" size={20} class="chev" />
              </a>
            </li>
          {/each}
          {#each needs as item (item)}
            <li class="row">
              <span class="row-lead"><Icon name="circle" size={26} /></span>
              <!-- Kemahasiswaan words these in Indonesian. -->
              <span
                class="row-main"
                lang={locale.language === "en" ? "id" : undefined}
              >
                <span class="row-title">{item.label}</span>
              </span>
              <span class="sr-only">{t("Not yet")}</span>
            </li>
          {/each}
        </ul>
      {/if}
      {#if requirements.length || all > rows}
        <p class="strip num">
          {#if requirements.length}
            <span
              >{t("{met} of {total} requirements met", {
                met: requirements.length - missing.length,
                total: requirements.length,
              })}</span
            >
          {/if}
          {#if all > rows}
            <a class="more" href="/record/skem"
              >{all - rows}
              {t("more")}<Icon name="arrow-right" size={16} class="nudge" /></a
            >
          {/if}
        </p>
      {/if}
    </div>
  {/if}
</section>

<style>
  .credits {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-5) var(--inset);
    color: var(--fg-muted);
  }
  p {
    margin: 0;
  }
  .amount {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
  }
  strong {
    color: var(--fg);
    font-size: var(--text-lg);
    font-weight: 600;
    line-height: 1.3;
    letter-spacing: -0.02em;
  }
  .none {
    color: var(--fg-faint);
    font-weight: 400;
  }
  .notes {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 var(--space-4);
    font-size: var(--text-sm);
  }
  b {
    color: var(--fg);
    font-weight: 500;
  }
  .complete {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    color: var(--success);
    font-weight: 500;
  }
  .warning {
    color: var(--warning);
  }
  .danger {
    color: var(--danger);
  }
  .strip .more {
    margin-inline-start: auto;
  }
</style>
