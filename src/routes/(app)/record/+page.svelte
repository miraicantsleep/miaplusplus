<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import CountUp from "$lib/components/ui/CountUp.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Meter from "$lib/components/ui/Meter.svelte";
  import {
    skemPlanStatuses,
    skemSample,
    skemStatuses,
    type SkemSemester,
  } from "$lib/workspace/data";
  import GradeChange from "$lib/workspace/record/GradeChange.svelte";
  import IpsChart from "$lib/workspace/record/IpsChart.svelte";
  import {
    academicRecord,
    creditTarget,
    currentSks,
    ipkMaximum,
    ipsSummary,
  } from "$lib/workspace/record/record";
  import TranscriptPanel from "$lib/workspace/record/TranscriptPanel.svelte";
  import SkemRequirements from "$lib/workspace/record/SkemRequirements.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  const ws = getWorkspace();
  /** SKS reference for the student's degree level; null when unknown. */
  const target = $derived(creditTarget(ws.degree));
  /** S2 and S3 students have no SKEM requirement, so it is not shown. */
  const showSkem = $derived(ws.skemRequired !== false);
  $effect(() => ws.ensureAcademicRecord());
  $effect(() => ws.ensureSkem());

  const record = $derived(academicRecord(ws.demo, ws.progress, ws.history));
  /** SKS on this semester's timetable, counted toward graduation. */
  const thisSemester = $derived(ws.demo ? 21 : currentSks(ws.courses));
  const summary = $derived(
    record.points.length > 1 ? ipsSummary(record.points) : null,
  );
  /** "75% · 36 to go" for a quantity toward its target. */
  function progress(value: number, target: number) {
    const left = Math.max(0, target - value);
    return {
      percent: Math.min(100, Math.round((value / target) * 100)),
      left: Number.isInteger(left) ? String(left) : left.toFixed(1),
    };
  }
  const skem = $derived(ws.demo ? skemSample : ws.skem.data);
  const skemLoading = $derived(
    !ws.demo &&
      !skem &&
      (ws.skem.loading || ws.skemState === "checking" || !ws.skemState),
  );
  const semesters = $derived(skem?.semesters ?? []);
  const skemUrl = $derived(
    skem?.applicationUrl || "https://kemahasiswaan.its.ac.id/beranda",
  );

  function upcoming(item: SkemSemester) {
    return (
      item.status === "not_started" &&
      skem?.currentSemester != null &&
      item.semester > skem.currentSemester
    );
  }
  function tone(item: SkemSemester) {
    if (upcoming(item)) return "neutral" as const;
    switch (item.status) {
      case "approved":
        return "success" as const;
      case "not_started":
      case "not_submitted":
        return "warning" as const;
      case "returned":
      case "incomplete":
        return "danger" as const;
      default:
        return "neutral" as const;
    }
  }
  /** Semesters whose application still has to be made or sent. */
  const pending = $derived(
    semesters.filter(
      (item) =>
        (item.status === "not_started" || item.status === "not_submitted") &&
        !upcoming(item),
    ).length,
  );
</script>

<PageHeader title={t("Record")}>
  {#snippet actions()}
    {#if ws.demo}<Badge icon="info">{t("Sample data")}</Badge>{/if}
  {/snippet}
</PageHeader>

<div class="content">
  <SyncNotices services={["mia", "progress", "history", "skem"]} />

  <!-- The four standing figures in one band; the detail behind each follows. -->
  <section aria-label={t("Progress at a glance")}>
    <dl class="summary" class:graduate={!showSkem}>
      <div class="stat ipk">
        <dt>{t("IPK")}</dt>
        <dd class="num">
          {#if ws.progressLoading}<span
              class="skeleton"
              style="width: 5rem; height: 1.75rem"
            ></span>{:else}
            <strong
              >{#if record.ipk != null}<CountUp
                  value={record.ipk}
                  decimals={2}
                />{:else}—{/if}</strong
            >
            <span class="of">{t("of")} {ipkMaximum.toFixed(2)}</span>
          {/if}
        </dd>
      </div>
      <div class="stat sks">
        <dt>{t("SKS earned")}</dt>
        <dd class="num">
          {#if ws.progressLoading}<span
              class="skeleton"
              style="width: 8rem; height: 1.75rem"
            ></span>{:else}
            <strong
              >{#if record.earned != null}<CountUp
                  value={record.earned}
                />{:else}—{/if}</strong
            >
            {#if thisSemester}<span class="of"
                >+ {thisSemester} {t("this semester")}</span
              >{/if}
            {#if target}{#if thisSemester}<span class="sep" aria-hidden="true"
                  >·</span
                >{/if}<span class="of">{t("of")} {target}</span>{/if}
            {#if record.earned != null && target}
              {@const after = record.earned + thisSemester}
              {@const left = Math.max(0, target - after)}
              <span class="bar">
                <Meter
                  value={record.earned}
                  pending={thisSemester}
                  max={target}
                  label={t("SKS toward graduation")}
                  valueText={t(
                    "{earned} SKS earned and {pending} this semester, of {target}",
                    { earned: record.earned, pending: thisSemester, target },
                  )}
                />
              </span>
              <span class="note-line">
                <span
                  >{Math.min(100, Math.round((after / target) * 100))}{t(
                    "% after this semester",
                  )}</span
                >
                <span
                  >{left === 0
                    ? t("Requirement reached")
                    : t("{value1} SKS to go", {
                        value1: Number.isInteger(left) ? left : left.toFixed(1),
                      })}{record.taken != null && record.taken !== record.earned
                    ? t(" · {value1} attempted", { value1: record.taken })
                    : ""}</span
                >
              </span>
            {/if}
          {/if}
        </dd>
      </div>
      {#if showSkem}
        <div class="stat skem-credits">
          <dt>{t("SKEM credits")}</dt>
          <dd class="num">
            {#if skemLoading}<span
                class="skeleton"
                style="width: 8rem; height: 1.75rem"
              ></span>{:else}
              <strong
                >{#if skem?.credits != null}<CountUp
                    value={skem.credits}
                    decimals={Number.isInteger(skem.credits) ? 0 : 1}
                  />{:else}—{/if}</strong
              >
              {#if skem?.target != null}<span class="of"
                  >{t("of")} {skem.target}</span
                >{/if}
              {#if skem?.credits != null && skem.target}
                {@const credits = progress(skem.credits, skem.target)}
                <span class="bar">
                  <Meter
                    value={skem.credits}
                    max={skem.target}
                    label={t("SKEM credits")}
                    valueText={t("{credits} of {target} credits", {
                      credits: skem.credits,
                      target: skem.target,
                    })}
                  />
                </span>
                <span class="note-line">
                  <span>{credits.percent}{t("% earned")}</span>
                  <span
                    >{credits.left === "0"
                      ? t("Target reached")
                      : t("{value1} credits to go", {
                          value1: credits.left,
                        })}</span
                  >
                </span>
              {/if}
            {/if}
          </dd>
        </div>
        <div class="stat skem-ipk">
          <dt>{t("IPK SKEM")}</dt>
          <dd class="num">
            {#if skemLoading}<span
                class="skeleton"
                style="width: 4rem; height: 1.75rem"
              ></span>{:else}
              <strong
                >{#if skem?.ipk != null}<CountUp
                    value={skem.ipk}
                    decimals={2}
                  />{:else}—{/if}</strong
              >
            {/if}
          </dd>
        </div>
      {/if}
    </dl>
  </section>

  <div class="pair">
    <section class="panel" aria-labelledby="ips-title">
      <header class="panel-head">
        <h2 id="ips-title">{t("IPS by semester")}</h2>
      </header>
      {#if record.points.length}
        {#if summary}
          <dl class="ips-facts">
            <div>
              <dt>{t("Latest")}</dt>
              <dd>
                <span class="fact num">{summary.latest.ips.toFixed(2)}</span>
                {#if summary.change != null && summary.previous}
                  <GradeChange
                    change={summary.change}
                    from={summary.previous.term}
                  />
                {/if}
              </dd>
            </div>
            {#each [{ label: t("Best"), point: summary.best }, { label: t("Lowest"), point: summary.lowest }] as fact (fact.label)}
              <div>
                <dt>{fact.label}</dt>
                <dd>
                  <span class="fact num">{fact.point.ips.toFixed(2)}</span>
                  <span class="term num"
                    ><span aria-hidden="true">S{fact.point.term}</span><span
                      class="sr-only">{t("in semester")} {fact.point.term}</span
                    ></span
                  >
                </dd>
              </div>
            {/each}
          </dl>
        {/if}
        <IpsChart points={record.points} ipk={record.ipk} height={180} />
      {:else}
        <p class="note" role={ws.historyLoading ? "status" : undefined}>
          {ws.historyLoading
            ? t("Loading semester grades…")
            : ws.history
              ? t("No grades published yet.")
              : t("Semester grades are unavailable.")}
        </p>
      {/if}
    </section>

    <section class="panel" aria-labelledby="transcript-title">
      <header class="panel-head">
        <h2 id="transcript-title">{t("Transcript")}</h2>
      </header>
      <TranscriptPanel pageIpk={record.ipk} />
    </section>
  </div>

  {#if showSkem}
    <section class="panel" aria-labelledby="skem-title">
      <header class="panel-head">
        <h2 id="skem-title">SKEM</h2>
        {#if skem?.complete}<Badge tone="success" icon="seal-check"
            >{t("Requirement complete")}</Badge
          >{/if}
        {#if !ws.demo}
          <a
            class="ext"
            href={skemUrl}
            target="_blank"
            rel="noopener noreferrer"
            onclick={(event) => ws.openExternal(event, skemUrl)}
            >{t("Open Kemahasiswaan")}
            <Icon name="arrow-square-out" size={14} /></a
          >
        {/if}
      </header>
      {#if skemLoading}
        <div class="skeletons" role="status" aria-label={t("Loading SKEM")}>
          {#each [1, 2, 3] as row (row)}<span
              class="skeleton"
              style="height: 1.25rem"
            ></span>{/each}
        </div>
      {:else if !skem}
        <EmptyState
          icon="graduation-cap"
          title={t("SKEM is unavailable")}
          compact
          level={3}
        >
          {ws.skemState === "failed"
            ? t("Reconnect Kemahasiswaan to load your SKEM credits.")
            : t("Kemahasiswaan did not return SKEM progress.")}
          {#snippet action()}
            {#if ws.skemState === "connected"}
              <Button
                size="sm"
                variant="secondary"
                icon="arrows-clockwise"
                loading={ws.skem.loading}
                onclick={() => ws.skem.load()}>{t("Try again")}</Button
              >
            {/if}
          {/snippet}
        </EmptyState>
      {:else}
        <div class="skem" class:has-requirements={!!skem.requirements?.length}>
          {#if skem.requirements?.length}
            <SkemRequirements requirements={skem.requirements} />
          {/if}

          <div class="applications">
            <h3>
              {t("Semester applications")}
              {#if pending}<span class="pending"
                  >{t("{count} to submit", { count: pending })}</span
                >{/if}
            </h3>
            {#if semesters.length}
              <div class="table-scroll">
                <table>
                  <thead>
                    <tr>
                      <th scope="col">{t("Semester")}</th>
                      <th scope="col" class="r">{t("Credits")}</th>
                      <th scope="col" class="r">{t("IP")}</th>
                      <th scope="col">{t("Status")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each semesters as item, index (item.semester)}
                      <tr
                        class="enter"
                        style:--i={index + 3}
                        class:current={item.semester === skem.currentSemester}
                      >
                        <th scope="row" class="num">
                          {item.semester}
                          {#if item.semester === skem.currentSemester}<span
                              class="now">{t("Current")}</span
                            >{/if}
                        </th>
                        <td class="r num">{item.credits ?? "—"}</td>
                        <td class="r num">{item.ip?.toFixed(2) ?? "—"}</td>
                        <td>
                          <Badge tone={tone(item)} size="sm" dot
                            >{upcoming(item)
                              ? t("Upcoming")
                              : t(skemStatuses[item.status])}</Badge
                          >
                        </td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {:else}
              <p class="note">
                {t(
                  "Semester statuses are unavailable. View your applications in Kemahasiswaan.",
                )}
              </p>
            {/if}
            {#if skem.plan}
              <!-- A separate step from the application: Kemahasiswaan's
                 plan page may name another semester, so it is not tied
                 to a row. -->
              <p class="plan facts num">
                <span
                  >{t("Rencana SKEM / Konversi:")}
                  {t(skemPlanStatuses[skem.plan.status])}</span
                >
                {#if skem.plan.activities}<span
                    >{skem.plan.activities}
                    {skem.plan.activities === 1
                      ? t("activity")
                      : t("activities")}</span
                  >{/if}
              </p>
            {/if}
          </div>
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .content {
    display: grid;
    gap: var(--space-4);
    max-width: 128rem;
    padding: var(--space-4) var(--page-gutter) 0;
  }

  /* Figures band: cells split by hairlines that follow the wrap. */
  .summary {
    display: grid;
    /* Phones: the two plain figures share a row above the two with meters. */
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-areas: "ipk skem-ipk" "sks sks" "skem skem";
    gap: 1px;
    margin: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--line);
  }
  @media (min-width: 30rem) {
    .summary {
      grid-template-areas: "ipk sks" "skem skem-ipk";
    }
  }
  @media (min-width: 72rem) {
    .summary {
      grid-template-columns: 1fr 1.6fr 1.6fr 1fr;
      grid-template-areas: "ipk sks skem skem-ipk";
    }
  }
  /* Without SKEM, the two MIA figures. */
  .summary.graduate {
    grid-template-areas: "ipk ipk" "sks sks";
  }
  @media (min-width: 30rem) {
    .summary.graduate {
      grid-template-columns: 1fr 2fr;
      grid-template-areas: "ipk sks";
    }
  }
  .stat {
    display: grid;
    align-content: start;
    gap: var(--space-1-5);
    padding: var(--space-3) var(--panel-pad) var(--space-4);
    background: var(--surface);
    animation: rise-in var(--dur-2) var(--ease-out) both;
  }
  .ipk {
    grid-area: ipk;
  }
  .sks {
    grid-area: sks;
  }
  .skem-credits {
    grid-area: skem;
  }
  .skem-ipk {
    grid-area: skem-ipk;
  }
  .stat:nth-child(2) {
    animation-delay: 20ms;
  }
  .stat:nth-child(3) {
    animation-delay: 40ms;
  }
  .stat:nth-child(4) {
    animation-delay: 60ms;
  }
  .stat dt {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .stat dd {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1-5) var(--space-1-5);
    margin: 0;
  }
  .bar,
  .note-line {
    flex-basis: 100%;
  }
  .bar {
    display: block;
    margin-top: var(--space-1);
  }
  .stat strong {
    font-size: var(--text-xl);
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  .of {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .sep {
    color: var(--fg-faint);
    font-size: var(--text-xs);
  }
  .note-line {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }

  .pair {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }
  @media (min-width: 64rem) {
    .pair {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  .panel {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    gap: var(--space-4);
    min-width: 0;
    padding: var(--panel-pad);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .panel-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .panel-head h2 {
    margin: 0;
    font-size: var(--text-md);
  }
  .ext {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-inline-start: auto;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    transition: color var(--dur-1) var(--ease-out);
  }
  .ext:hover {
    color: var(--fg);
  }
  .skeletons {
    display: grid;
    gap: var(--space-3);
  }

  .ips-facts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-8);
    margin: 0;
  }
  .ips-facts > div {
    display: grid;
    gap: var(--space-0-5);
  }
  .ips-facts dt {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .ips-facts dd {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    margin: 0;
  }
  .fact {
    font-size: var(--text-md);
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .term {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }

  /* SKEM: requirements beside the semester applications once there is room. */
  .skem {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
    align-items: start;
  }
  @container (min-width: 52rem) {
    .skem.has-requirements {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: var(--space-8);
    }
  }
  h3 {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .pending {
    color: var(--warning);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  /* The plan is a separate step from the application, so it reads as a
     quiet second line rather than a second badge. */
  .plan {
    margin: var(--space-2) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .note {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .applications {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
  }
  /* At 320px the four columns may not fit: the table scrolls, not the page. */
  .table-scroll {
    margin-inline: calc(var(--space-2) * -1);
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  thead th {
    padding: var(--space-1-5) var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    text-align: start;
  }
  tbody th,
  td {
    padding: var(--space-1-5) var(--space-2);
    text-align: start;
  }
  /* The table reaches past the text only so the current row's tint has
     room; its hairlines keep to the text's edges, like the page's. */
  th,
  td {
    background: linear-gradient(var(--line), var(--line)) no-repeat left
      bottom / 100% 1px;
  }
  tr > :first-child {
    background-position: right bottom;
    background-size: calc(100% - var(--space-2)) 1px;
  }
  tr > :last-child {
    background-size: calc(100% - var(--space-2)) 1px;
  }
  tbody tr:last-child > * {
    background: none;
  }
  tbody th {
    font-weight: 600;
  }
  .r {
    text-align: end;
  }
  tbody tr {
    transition: background-color var(--dur-1) var(--ease-out);
  }
  tbody tr:hover {
    background: var(--hover);
  }
  tr.current {
    background: var(--surface-2);
  }
  tr.current > :first-child {
    border-radius: var(--radius-xs) 0 0 var(--radius-xs);
  }
  tr.current > :last-child {
    border-radius: 0 var(--radius-xs) var(--radius-xs) 0;
  }
  .now {
    margin-inline-start: var(--space-1-5);
    color: var(--accent-ink);
    font-size: var(--text-2xs);
    font-weight: 500;
  }
  /* Phones: the panels sit on the page, parted by a hairline and space,
     so the figures get the full width instead of a frame in a frame. */
  @media (max-width: 47.99rem) {
    .pair {
      gap: var(--space-8);
    }
    .panel {
      padding: var(--space-8) 0 0;
      border: 0;
      border-top: 1px solid var(--line);
      border-radius: 0;
      background: none;
    }
  }
</style>
