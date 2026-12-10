<script lang="ts">
  import { locale, serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { prefersReducedMotion } from "svelte/motion";
  import { slide } from "svelte/transition";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import { sampleTranscript } from "../data";
  import {
    average,
    bySemester,
    distribution,
    gradedCourses,
  } from "./transcript";

  import { getWorkspace } from "../workspace.svelte";

  /**
   * Every course on the MIA transcript by semester, with a count of each
   * letter grade.
   */
  let {
    pageIpk = null,
  }: {
    /** MIA's IPK already shown at the top of the page, if any. */
    pageIpk?: number | null;
  } = $props();
  const ws = getWorkspace();

  const data = $derived(ws.demo ? sampleTranscript() : ws.transcript);
  /** One IPK per page: a worked-out one only stands in when MIA gave none. */
  const showComputed = $derived(data?.ipk == null && pageIpk == null);
  const courses = $derived(
    gradedCourses(data?.transkrip ?? [], locale.language),
  );
  const semesters = $derived(bySemester(courses));
  const computed = $derived(average(courses));
  const letters = $derived(distribution(courses));
  const loading = $derived(
    !ws.demo && !data && !ws.transcriptError && ws.miaState !== "failed",
  );

  let openSemester = $state<string>();
</script>

<!-- A failed record request is already the page's notice; this one is only
     for the transcript failing on its own. -->
{#if data && ws.transcriptError && !ws.record.error && ws.miaState === "connected"}
  <Notice tone="warning">
    {serviceMessage(ws.transcriptError)}
    {t("Showing the last successful transcript.")}
    {#snippet action()}
      <Button size="sm" variant="secondary" onclick={() => ws.record.load()}
        >{t("Try again")}</Button
      >
    {/snippet}
  </Notice>
{/if}

{#if loading}
  <div class="rows" role="status" aria-label={t("Loading transcript")}>
    {#each [1, 2, 3] as row (row)}<span class="skeleton" style="height: 1.25rem"
      ></span>{/each}
  </div>
{:else if !data}
  <EmptyState
    icon="graduation-cap"
    title={t("The transcript is unavailable")}
    compact
    level={3}
  >
    {serviceMessage(ws.transcriptError) ||
      t("Connect MIA to load your transcript.")}
    {#snippet action()}
      {#if ws.transcriptError && ws.miaState === "connected"}
        <Button
          size="sm"
          variant="secondary"
          icon="arrows-clockwise"
          onclick={() => ws.record.load()}>{t("Try again")}</Button
        >
      {/if}
    {/snippet}
  </EmptyState>
{:else if !courses.length}
  <p class="note">{t("No grades published yet.")}</p>
{:else}
  <div class="top">
    <dl class="totals num">
      <div>
        <dt>{t("Courses")}</dt>
        <dd>{courses.length}</dd>
      </div>
      <div>
        <dt>{t("SKS graded")}</dt>
        <dd>{courses.reduce((sum, c) => sum + c.sks, 0)}</dd>
      </div>
      {#if showComputed}
        <!-- MIA gave no IPK anywhere, so one worked out from grades stands in. -->
        <div>
          <dt>{t("IPK from grades")}</dt>
          <dd>{computed?.toFixed(2) ?? "—"}</dd>
        </div>
      {/if}
    </dl>
    <ul class="letters" aria-label={t("Grades by letter")}>
      {#each letters as item (item.letter)}
        <li>
          <span class="plate">{item.letter}</span>
          <span class="num">{item.count}</span>
        </li>
      {/each}
    </ul>
  </div>

  <ul class="semesters">
    {#each semesters as group (group.id)}
      {@const open = openSemester === group.id}
      <li>
        <button
          type="button"
          class="semester"
          aria-expanded={open}
          onclick={() => (openSemester = open ? undefined : group.id)}
        >
          <span>{group.label}</span>
          <span class="num meta">{group.sks} SKS</span>
          <span class="num ips">{t("IPS")} {group.ips?.toFixed(2) ?? "—"}</span>
          <Icon name="caret-down" size={14} class={open ? "flip" : ""} />
        </button>
        {#if open}
          <div
            class="table-scroll"
            transition:slide={{
              duration: prefersReducedMotion.current ? 0 : 160,
            }}
          >
            <table>
              <thead>
                <tr>
                  <th scope="col" class="code-col">{t("Code")}</th>
                  <th scope="col">{t("Course")}</th>
                  <th scope="col" class="n">SKS</th>
                  <th scope="col" class="n">{t("Grade")}</th>
                </tr>
              </thead>
              <tbody>
                {#each group.courses as course (course.code)}
                  <tr>
                    <td class="plate-cell code-col">{course.code}</td>
                    <th scope="row">
                      <span class="course-title">{course.name}</span>
                      <span class="course-code-sub">{course.code}</span>
                    </th>
                    <td class="n num">{course.sks}</td>
                    <td class="n"><span class="plate">{course.letter}</span></td
                    >
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
  {#if showComputed}
    <p class="note">{t("Calculated from graded courses.")}</p>
  {/if}
{/if}

<style>
  .rows {
    display: grid;
    gap: var(--space-2);
  }
  .note {
    margin: var(--space-3) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3) var(--space-6);
    margin-bottom: var(--space-3);
  }
  /* Not the shared .facts run: these are labelled totals, with no dots. */
  .totals {
    display: flex;
    gap: var(--space-6);
    margin: 0;
  }
  .totals dt {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .totals dd {
    margin: 0;
    font-size: var(--text-md);
    font-weight: 600;
  }
  .letters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .letters li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    font-size: var(--text-sm);
  }
  .plate {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 1.75rem;
    height: 1.25rem;
    padding: 0 0.3125rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    font: 500 var(--text-xs) / 1 var(--font-mono);
    text-align: center;
  }
  .semesters {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .semesters > li {
    border-top: 1px solid var(--line);
  }
  .semester {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: var(--space-4);
    width: calc(100% + var(--space-4));
    margin-inline: calc(var(--space-2) * -1);
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: var(--text-sm);
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .semester:hover {
    background: var(--hover);
  }
  .meta {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .ips {
    font-weight: 600;
  }
  .semester :global(.icon) {
    transition: rotate var(--dur-2) var(--ease-out);
  }
  .semester :global(.flip) {
    rotate: 180deg;
  }
  .table-scroll {
    overflow-x: auto;
  }
  table {
    width: 100%;
    margin: 0 0 var(--space-3);
    border-collapse: collapse;
    font-size: var(--text-xs);
  }
  th,
  td {
    padding: var(--space-1-5) var(--space-2);
    border-bottom: 1px solid var(--line);
    font-weight: 400;
    text-align: start;
  }
  th:first-child,
  td:first-child {
    padding-inline-start: 0;
  }
  th:last-child,
  td:last-child {
    padding-inline-end: 0;
  }
  thead th {
    color: var(--fg-muted);
    font-weight: 500;
  }
  tbody tr {
    transition: background-color var(--dur-1) var(--ease-out);
  }
  tbody tr:hover {
    background: var(--hover);
  }
  .n {
    text-align: end;
  }
  .plate-cell {
    font: 500 var(--text-xs) / 1.5 var(--font-mono);
    white-space: nowrap;
  }
  .course-title {
    display: block;
  }
  .course-code-sub {
    display: none;
    color: var(--fg-muted);
    font: 500 var(--text-2xs) / 1.4 var(--font-mono);
  }
  @media (max-width: 34rem) {
    .code-col {
      display: none;
    }
    th:nth-child(2),
    td:nth-child(2) {
      padding-inline-start: 0;
    }
    .course-code-sub {
      display: block;
    }
  }
</style>
