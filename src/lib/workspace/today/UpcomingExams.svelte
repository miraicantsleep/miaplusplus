<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { formatDay } from "../display-format.svelte";
  import { examCountdown, examKind } from "../schedule/exam-text";
  import { examSoon, type ExamItem } from "../schedule/exams";
  import { examTopic } from "../schedule/schedule";
  import { getWorkspace } from "../workspace.svelte";

  /** The next exams and special sessions: when, which course, where, and how
   *  many days there are to go. Nothing at all without any. */
  const ws = getWorkspace();
  const exams = $derived(ws.soonExams.slice(0, 3));
  /** A phone sets them on the page like the lists around them. */
  const phone = new MediaQuery("(max-width: 47.99rem)");
  const near = (exam: ExamItem) => examSoon(exam.date, ws.today);
</script>

{#snippet body(exam: ExamItem)}
  {@const topic = examTopic(exam)}
  <span class="date num">
    <strong
      >{formatDay(exam.date, {
        weekday: "short",
        day: "numeric",
        month: "short",
      })}</strong
    >
    <span>{[exam.time, exam.endTime].filter(Boolean).join("–")}</span>
  </span>
  <span class="row-main">
    <span class="name">
      <CourseTag name={exam.courseIdentity ?? exam.course} size="sm" />
      <span class="row-title">{exam.course}</span>
      <Badge size="sm" tone={near(exam) ? "accent" : "neutral"}
        >{examKind(exam.kind)}</Badge
      >
    </span>
    {#if topic || exam.location}
      <span class="row-sub facts">
        {#if topic}<span>{topic}</span>{/if}
        {#if exam.location}
          <span><span class="plate small">{exam.location}</span></span>
        {/if}
      </span>
    {/if}
  </span>
  <span class={["left num", { soon: near(exam) }]}
    >{examCountdown(exam.date, ws.today)}</span
  >
{/snippet}

{#if exams.length}
  <section class="section" aria-labelledby="exams-title">
    <header class="section-head">
      <h2 id="exams-title">
        {t("Upcoming exams")}<span class="n num">{ws.soonExams.length}</span>
      </h2>
      <a class="more" href="/schedule/exams"
        >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
      >
    </header>
    <ul class={["rows", { flat: phone.current }]}>
      {#each exams as exam, index (exam.id)}
        <li class="enter" style:--i={index}>
          {#if exam.event}
            {@const event = exam.event}
            <button
              type="button"
              class="row"
              onclick={() => ws.openEvent(event)}>{@render body(exam)}</button
            >
          {:else if exam.url}
            {@const url = exam.url}
            <a
              class="row"
              href={url}
              target="_blank"
              rel="noopener noreferrer"
              onclick={(event) => ws.openExternal(event, url)}
              >{@render body(exam)}</a
            >
          {:else}
            <div class="row">{@render body(exam)}</div>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .row {
    display: grid;
    grid-template-columns: 8rem minmax(0, 1fr) auto;
    align-items: center;
  }
  .date {
    display: grid;
    gap: var(--space-0-5);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    line-height: 1.4;
  }
  .date strong {
    color: var(--fg);
    font-weight: 600;
  }
  .row-main {
    gap: var(--space-1);
  }
  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2-5);
    min-width: 0;
  }
  .left {
    color: var(--fg-muted);
    font-size: var(--text-sm);
    white-space: nowrap;
  }
  .soon {
    color: var(--accent-ink);
    font-weight: 500;
  }
  /* The date leads its row like a heading, over the exam it names, and says
     at its end how many days there are to go. */
  @container rows (max-width: 41.99rem) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto;
      grid-template-areas: "date left" "main main";
      row-gap: var(--space-2);
    }
    .date {
      display: flex;
      flex-wrap: wrap;
      grid-area: date;
      gap: 0 var(--space-2);
    }
    .row-main {
      grid-area: main;
      min-height: 0;
    }
    .left {
      grid-area: left;
    }
  }
</style>
