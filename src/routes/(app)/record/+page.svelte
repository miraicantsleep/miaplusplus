<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Figures from "$lib/workspace/record/Figures.svelte";
  import GradeChange from "$lib/workspace/record/GradeChange.svelte";
  import IpsChart from "$lib/workspace/record/IpsChart.svelte";
  import {
    academicRecord,
    creditTarget,
    currentSks,
    ipkMaximum,
    ipsSummary,
    progress,
  } from "$lib/workspace/record/record";
  import SkemSummary from "$lib/workspace/record/SkemSummary.svelte";
  import TranscriptSummary from "$lib/workspace/record/TranscriptSummary.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * Record: the IPK and the SKS toward the degree, how each semester went,
   * and the transcript; beside them, where SKEM stands. The transcript and
   * SKEM have pages of their own for the rest.
   */
  const ws = getWorkspace();
  $effect(() => ws.ensureAcademicRecord());
  $effect(() => ws.ensureSkem());

  const record = $derived(academicRecord(ws.demo, ws.progress, ws.history));
  /** SKS reference for the student's degree level; null when unknown. */
  const target = $derived(creditTarget(ws.degree));
  /** SKS on this semester's timetable, counted toward graduation. */
  const thisSemester = $derived(ws.demo ? 21 : currentSks(ws.courses));
  /** What is still missing once this semester is passed. */
  const toGo = $derived.by(() => {
    if (record.earned == null || !target) return "";
    if (record.earned >= target) return t("Requirement reached");
    const { left } = progress(record.earned + thisSemester, target);
    return left
      ? t("{value1} SKS to go", { value1: left })
      : t("Reached after this semester");
  });
  const summary = $derived(ipsSummary(record.points));
</script>

<PageHeader title={t("Record")} />

<div class="page-body">
  <SyncNotices services={["mia", "progress", "history", "skem"]} />

  <div class="split">
    <div>
      <div>
        <Figures
          label={t("Progress at a glance")}
          loading={ws.progressLoading}
          figures={[
            {
              label: t("IPK"),
              value: record.ipk,
              of: ipkMaximum,
              decimals: 2,
              main: true,
            },
            {
              label: t("SKS earned"),
              value: record.earned,
              of: target,
              meter: {
                label: t("SKS toward graduation"),
                text: t(
                  "{earned} SKS earned and {pending} this semester, of {target}",
                  {
                    earned: record.earned ?? 0,
                    pending: thisSemester,
                    target: target ?? 0,
                  },
                ),
                pending: thisSemester,
                start: thisSemester
                  ? t("+{count} this semester", { count: thisSemester })
                  : "",
                end: toGo,
              },
            },
          ]}
        />

        <section class="section" aria-labelledby="ips-title">
          <header class="section-head">
            <h2 id="ips-title">{t("IPS by semester")}</h2>
            {#if summary?.previous && summary.change != null}
              <p class="end latest num">
                {t("Latest")}
                <strong>{summary.latest.ips.toFixed(2)}</strong>
                <GradeChange
                  change={summary.change}
                  from={summary.previous.term}
                />
              </p>
            {/if}
          </header>
          <div class="panel">
            {#if record.points.length}
              <IpsChart points={record.points} ipk={record.ipk} />
            {:else if ws.historyLoading}
              <span
                class="skeleton chart"
                role="status"
                aria-label={t("Loading semester grades…")}
              ></span>
            {:else}
              <p class="note">
                {ws.history
                  ? t("No grades published yet.")
                  : t("Semester grades are unavailable.")}
              </p>
            {/if}
          </div>
        </section>

        <TranscriptSummary />
      </div>
      <!-- S2 and S3 students have no SKEM requirement. -->
      {#if ws.skemRequired !== false}
        <aside><SkemSummary /></aside>
      {/if}
    </div>
  </div>
</div>

<style>
  .latest {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin: 0;
  }
  .latest strong {
    color: var(--fg);
    font-weight: 600;
  }
  /* The badge is taller than the line it ends, not than the heading's. */
  .latest :global(.badge) {
    margin-block: calc(var(--space-1) * -1);
  }
  /* As tall as the chart that takes its place. */
  .chart {
    height: 240px;
  }
  .note {
    margin: 0;
    color: var(--fg-muted);
  }
</style>
