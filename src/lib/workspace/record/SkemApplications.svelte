<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { skemPlanStatuses, skemStatuses, type SkemProgress } from "../data";
  import { applicationNeed, pendingApplications, upcoming } from "./skem";

  /**
   * The SKEM application of each semester: where it stands and what it
   * brought in. Only one that needs something from the student has a badge.
   */
  let { skem }: { skem: SkemProgress } = $props();

  const semesters = $derived(skem.semesters ?? []);
  const pending = $derived(pendingApplications(skem));
</script>

<section class="section" aria-labelledby="applications-title">
  <header class="section-head">
    <h2 id="applications-title">{t("Semester applications")}</h2>
    {#if pending}
      <span class="end pending num"
        >{t("{count} to submit", { count: pending })}</span
      >
    {/if}
  </header>
  {#if semesters.length}
    <ol class="rows">
      {#each semesters as item (item.semester)}
        {@const current = item.semester === skem.currentSemester}
        {@const ahead = upcoming(item, skem.currentSemester)}
        {@const need = applicationNeed(item, skem.currentSemester)}
        <li>
          <div class="row">
            <span class="row-lead number num" class:current>
              <span
                ><span class="sr-only"
                  >{t("Semester")}
                </span>{item.semester}</span
              >
            </span>
            <span class="row-main">
              <span
                class="row-title"
                class:quiet={ahead || item.status === "unavailable"}
              >
                {#if need}
                  <Badge size="sm" tone={need}
                    >{t(skemStatuses[item.status])}</Badge
                  >
                {:else}
                  {ahead ? t("Upcoming") : t(skemStatuses[item.status])}
                {/if}
              </span>
              {#if current}
                <span class="row-sub current">{t("Current semester")}</span>
              {/if}
              {#if item.credits != null || item.ip != null}
                <span class="row-sub facts result num">
                  {#if item.credits != null}
                    <span>{t("{count} credits", { count: item.credits })}</span>
                  {/if}
                  {#if item.ip != null}
                    <span class="ip">{t("IP")} {item.ip.toFixed(2)}</span>
                  {/if}
                </span>
              {/if}
            </span>
          </div>
        </li>
      {/each}
    </ol>
  {:else}
    <p>
      {t(
        "Semester statuses are unavailable. View your applications in Kemahasiswaan.",
      )}
    </p>
  {/if}
  {#if skem.plan}
    <!-- A step of its own beside the application: Kemahasiswaan's plan page
         may name another semester, so it is not tied to a row. -->
    <p class="facts num">
      <span
        >{t("Rencana SKEM / Konversi:")}
        {t(skemPlanStatuses[skem.plan.status])}</span
      >
      {#if skem.plan.activities}
        <span
          >{skem.plan.activities}
          {skem.plan.activities === 1 ? t("activity") : t("activities")}</span
        >
      {/if}
    </p>
  {/if}
</section>

<style>
  p {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .section-head .pending {
    color: var(--warning);
  }
  .number {
    color: var(--fg);
    font-size: var(--text-md);
    font-weight: 600;
  }
  .quiet {
    color: var(--fg-muted);
  }
  .current {
    color: var(--accent-ink);
  }
  /* With room, credits and IP each keep a column of their own down the list.
     A narrow one has them under the status, which may need its whole width. */
  @container rows (min-width: 42rem) {
    .result {
      position: absolute;
      inset: var(--space-4) var(--inset) auto auto;
      display: grid;
      grid-template-columns: 7rem 5rem;
      align-content: center;
      gap: 0;
      height: var(--row-text);
      text-align: end;
    }
    .result > * {
      margin: 0;
      padding: 0;
    }
    .result > ::before {
      content: none;
    }
    .ip {
      grid-column: 2;
    }
  }
</style>
