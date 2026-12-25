<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import { SvelteMap } from "svelte/reactivity";
  import { slide } from "svelte/transition";
  import { navigating, page } from "$app/state";
  import { locale, serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import { academicRecord } from "$lib/workspace/record/record";
  import { transcriptFacts } from "$lib/workspace/record/summary";
  import {
    average,
    bySemester,
    distribution,
    gradedCourses,
    transcriptSource,
    type GradedCourse,
  } from "$lib/workspace/record/transcript";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * The MIA transcript: how the grades spread, then every course under the
   * semester it was counted in.
   */
  const ws = getWorkspace();
  $effect(() => ws.ensureAcademicRecord());

  const transcript = $derived(transcriptSource(ws));
  const courses = $derived(
    gradedCourses(transcript.data?.transkrip ?? [], locale.language),
  );
  const semesters = $derived(bySemester(courses));
  const error = $derived(serviceMessage(ws.transcriptError));

  const record = $derived(academicRecord(ws.demo, ws.progress, ws.history));
  /** MIA's own IPK is on Record. One worked out from these grades stands in
   *  only when MIA gave none. */
  const workedOut = $derived(
    ws.progressLoading || record.ipk != null || transcript.data?.ipk != null
      ? null
      : average(courses),
  );
  /** What the numbers leave open, below the list. */
  const note = $derived.by(() => {
    const { taken, earned } = record;
    const lines: string[] = [];
    if (workedOut !== null)
      lines.push(t("IPK calculated from graded courses."));
    if (taken != null && earned != null && taken !== earned)
      lines.push(
        t("{taken} SKS attempted, {earned} earned.", { taken, earned }),
      );
    return lines.join(" ");
  });

  /** Semesters the student opened or folded. The one pressed on Record
   *  starts open, or else the newest. */
  const folds = new SvelteMap<string, boolean>();
  const wanted = page.url.searchParams.get("semester");
  const first = $derived(
    semesters.find((semester) => semester.id === wanted) ?? semesters[0],
  );
  /** Back from another page: the router puts the list where it was left. */
  const returned = navigating.type === "popstate";
  /** After the frame, so it lands after the router's own scroll to the top. */
  function bringUp(node: HTMLElement) {
    const frame = requestAnimationFrame(() => node.scrollIntoView());
    return () => cancelAnimationFrame(frame);
  }
</script>

{#snippet retry(size?: "sm")}
  <Button
    {size}
    icon="arrows-clockwise"
    loading={ws.record.loading}
    onclick={() => ws.record.load()}>{t("Try again")}</Button
  >
{/snippet}

{#snippet courseRow(course: GradedCourse)}
  <div class="row">
    <span class="row-lead">
      <span class="plate grade"
        ><span class="sr-only">{t("Grade")} </span>{course.letter}</span
      >
    </span>
    <span class="row-main">
      <span class="row-title">{course.name}</span>
      {#if course.code}
        <span class="row-sub"><span class="code">{course.code}</span></span>
      {/if}
    </span>
    <span class="row-end num">{course.sks} SKS</span>
  </div>
{/snippet}

<PageHeader
  title={t("Transcript")}
  back={{ href: "/record", label: t("Record") }}
>
  {#snippet context()}
    {#if courses.length}
      {#each transcriptFacts(courses) as fact (fact)}
        <span class="num">{fact}</span>
      {/each}
      {#if workedOut !== null}
        <span class="num">{t("IPK from grades")} {workedOut.toFixed(2)}</span>
      {/if}
    {/if}
  {/snippet}
</PageHeader>

<div class="page-body">
  {#if ws.miaState === "failed"}
    <SyncNotices services={["mia"]} />
  {:else if transcript.data && error}
    <Notice>
      {error}
      {t("Showing the last successful transcript.")}
      {#snippet action()}{@render retry("sm")}{/snippet}
    </Notice>
  {/if}

  {#if transcript.loading || courses.length}
    <section aria-label={t("Grades by letter")}>
      {#if transcript.loading}
        <div class="panel letters">
          {#each { length: 5 } as _, index (index)}
            <div><span class="skeleton"></span></div>
          {/each}
        </div>
      {:else}
        <dl class="panel letters num">
          {#each distribution(courses) as { letter, count } (letter)}
            <div>
              <dt>{letter}</dt>
              <dd>{count}</dd>
            </div>
          {/each}
        </dl>
      {/if}
    </section>

    <section class="section" aria-labelledby="semesters-title">
      <header class="section-head">
        <h2 id="semesters-title">{t("Courses by semester")}</h2>
      </header>
      {#if transcript.loading}
        <RowSkeletons label={t("Loading transcript")} />
      {:else}
        <div class="rows">
          {#each semesters as semester, index (semester.id)}
            {@const open = folds.get(semester.id) ?? semester === first}
            <section
              {@attach !returned &&
                index > 0 &&
                semester.id === wanted &&
                bringUp}
            >
              <h3>
                <button
                  type="button"
                  class="band"
                  aria-expanded={open}
                  onclick={() => folds.set(semester.id, !open)}
                >
                  <span
                    >{semester.label}
                    <Icon name="caret-down" size={18} class="caret" /></span
                  >
                  <span class="end facts num">
                    <span>{semester.sks} SKS</span>
                    <span>{t("IPS")} {semester.ips?.toFixed(2) ?? "—"}</span>
                  </span>
                </button>
              </h3>
              {#if open}
                <ul
                  transition:slide={{
                    duration: prefersReducedMotion.current ? 0 : 180,
                  }}
                >
                  {#each semester.courses as course, place (place)}
                    <li>{@render courseRow(course)}</li>
                  {/each}
                </ul>
              {/if}
            </section>
          {/each}
        </div>
        {#if note}<p class="note num">{note}</p>{/if}
      {/if}
    </section>
  {:else if transcript.data}
    <EmptyState icon="graduation-cap" title={t("No grades yet")}>
      {t("Grades appear here once your lecturers publish them in MIA.")}
    </EmptyState>
  {:else}
    <EmptyState
      icon="cloud-slash"
      title={t("The transcript is unavailable")}
      action={ws.miaState === "connected" ? retry : undefined}
    >
      {error || t("Connect MIA to load your transcript.")}
    </EmptyState>
  {/if}
</div>

<style>
  /* Even columns, yet never narrower than their count: with large text two
     counts side by side would read as one number. */
  .letters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3) var(--space-4);
  }
  .letters > div {
    flex: 1 0 1.25rem;
    min-width: max-content;
  }
  .letters .skeleton {
    max-width: 3rem;
    height: 3.375rem;
  }
  dt {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  dd {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: 600;
    line-height: 1.3;
  }
  h3 {
    margin: 0;
  }
  .band {
    width: 100%;
    border: 0;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  /* A finger leaves no hover behind on the semester it pressed. */
  @media (hover: hover) {
    .band:hover {
      background: var(--hover);
    }
  }
  .band:active {
    background: var(--hover);
  }
  .band:focus-visible {
    outline-offset: -3px;
    border-radius: var(--radius-lg);
  }
  .band .end {
    flex: none;
  }
  ul {
    border-top: 1px solid var(--line);
  }
  /* As wide as a course tag, so grades and tags share a line. */
  .grade {
    justify-content: center;
    width: 100%;
  }
  .code {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }
  .note {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* Tall enough to press: 48px with its padding. */
  @media (pointer: coarse) {
    .band {
      line-height: 1.5;
    }
  }
</style>
