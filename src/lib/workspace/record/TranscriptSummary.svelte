<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { courseCount } from "./summary";
  import {
    bySemester,
    distribution,
    gradedCourses,
    transcriptSource,
  } from "./transcript";

  /** The transcript in short: how the grades spread, then the newest
   *  semesters, each of which opens on its own courses. */
  const ws = getWorkspace();

  const transcript = $derived(transcriptSource(ws));
  const courses = $derived(
    gradedCourses(transcript.data?.transkrip ?? [], locale.language),
  );
  /** The transcript failed alone, so no notice on the page says it is old. */
  const outdated = $derived(!!ws.transcriptError && !ws.historyError);
</script>

<section class="section" aria-labelledby="transcript-title">
  <header class="section-head">
    <h2 id="transcript-title">
      {t("Transcript")}
      {#if courses.length}
        <span class="n num">{courseCount(courses.length)}</span>
      {/if}
    </h2>
    <a class="more" href="/record/transcript"
      >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
    >
  </header>
  {#if transcript.loading}
    <RowSkeletons label={t("Loading transcript")} count={3} />
  {:else if !courses.length}
    <div class="rows">
      <p class="strip">
        {transcript.data
          ? t("No grades published yet.")
          : t("The transcript is unavailable")}
      </p>
    </div>
  {:else}
    <div class="rows">
      <div role="group" aria-label={t("Grades by letter")}>
        <dl class="strip num">
          {#each distribution(courses) as { letter, count } (letter)}
            <div>
              <dt class="plate small">{letter}</dt>
              <dd>{count}</dd>
            </div>
          {/each}
        </dl>
      </div>
      <ul>
        {#each bySemester(courses).slice(0, 5) as semester (semester.id)}
          <li>
            <a
              class="row"
              href="/record/transcript?semester={encodeURIComponent(
                semester.id,
              )}"
            >
              <span class="row-lead ips num">
                <span class="value">{semester.ips?.toFixed(2) ?? "—"}</span>
                <span class="unit">{t("IPS")}</span>
              </span>
              <span class="row-main">
                <span class="row-title">{semester.label}</span>
                <span class="row-sub facts num">
                  <span>{courseCount(semester.courses.length)}</span>
                  <span>{semester.sks} SKS</span>
                </span>
              </span>
              <Icon name="caret-right" size={20} class="chev" />
            </a>
          </li>
        {/each}
      </ul>
      {#if outdated}
        <p class="strip">{t("Showing the last successful transcript.")}</p>
      {/if}
    </div>
  {/if}
</section>

<style>
  dl {
    gap: var(--space-2) var(--space-4);
    padding-block: var(--space-2-5);
  }
  dl div {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  dt {
    justify-content: center;
    min-width: 2.25rem;
  }
  /* The five letters most students have fit on one line of a small phone. */
  @media (max-width: 47.99rem) {
    dl {
      column-gap: var(--space-3);
    }
    dl div {
      gap: var(--space-1-5);
    }
    dt {
      min-width: 1.875rem;
    }
  }
  dd {
    margin: 0;
    color: var(--fg);
    font-weight: 500;
  }
  .ips {
    gap: var(--space-0-5);
  }
  .value {
    color: var(--fg);
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.01em;
  }
  .unit {
    font-size: var(--text-xs);
  }
</style>
