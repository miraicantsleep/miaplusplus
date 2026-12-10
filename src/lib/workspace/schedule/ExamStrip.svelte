<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";
  import { daysUntilDate, type ExamItem } from "./exams";

  let {
    exams,
    today,
    heading = "Upcoming exams",
    compact = false,
  }: {
    exams: ExamItem[];
    today: string;
    heading?: "Upcoming exams" | "Exams & special sessions";
    compact?: boolean;
  } = $props();

  const ws = getWorkspace();
  const shortDate: Intl.DateTimeFormatOptions = {
    weekday: "short",
    day: "numeric",
    month: "short",
  };

  function countdown(date: string) {
    const days = daysUntilDate(date, today);
    if (days <= 0) return t("Today");
    if (days === 1) return t("Tomorrow");
    return t("In {count} days", { count: days });
  }

  function kindLabel(kind: ExamItem["kind"]) {
    if (kind === "UTS") return "UTS";
    if (kind === "UAS") return "UAS";
    if (kind === "Exam") return t("Exam");
    return t("Special session");
  }

  function open(event: MouseEvent, exam: ExamItem) {
    if (exam.event) {
      event.preventDefault();
      ws.openEvent(exam.event);
    } else if (exam.url) {
      ws.openExternal(event, exam.url);
    }
  }
</script>

{#if exams.length}
  <section class="exams" class:compact aria-labelledby="exams-heading">
    <header class="head">
      <h2 id="exams-heading">
        {t(heading)}
        <span class="n num">{exams.length}</span>
      </h2>
    </header>
    <ul class="rows">
      {#each exams as exam, index (exam.id)}
        {@const range = exam.endTime
          ? `${exam.time}–${exam.endTime}`
          : exam.time}
        {@const tag = exam.courseIdentity ?? exam.course}
        {@const soon = daysUntilDate(exam.date, today) <= 3}
        <li class="enter" style:--i={index}>
          {#if exam.event || exam.url}
            <a
              class="row interactive"
              href={exam.url ?? "#"}
              target={exam.event ? undefined : "_blank"}
              rel={exam.event ? undefined : "noopener noreferrer"}
              onclick={(e) => open(e, exam)}
            >
              {@render rowBody(exam, range, tag, soon)}
            </a>
          {:else}
            <div class="row">{@render rowBody(exam, range, tag, soon)}</div>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

{#snippet rowBody(exam: ExamItem, range: string, tag: string, soon: boolean)}
  <div class="date-col num">
    <span class="day">{formatDay(exam.date, shortDate)}</span>
    <span class="time">{range}</span>
  </div>
  <div class="info">
    <div class="top">
      <CourseTag name={tag} size="sm" />
      <span class="course">{exam.course}</span>
      <Badge
        size="sm"
        tone={soon && exam.kind !== "Special" ? "accent" : "neutral"}
        >{kindLabel(exam.kind)}</Badge
      >
    </div>
    {#if exam.title !== exam.course || exam.location}
      <div class="sub facts">
        {#if exam.title !== exam.course}
          <span class="title">{exam.title}</span>
        {/if}
        {#if exam.location}
          <span><span class="plate">{exam.location}</span></span>
        {/if}
      </div>
    {/if}
  </div>
  <span class="when num" class:soon>
    {countdown(exam.date)}
    {#if exam.url && !exam.event}
      <Icon name="arrow-square-out" size={13} class="nudge" />
    {/if}
  </span>
{/snippet}

<style>
  .exams {
    display: grid;
    gap: var(--space-2);
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-1-5);
    font-size: var(--text-sm);
    font-weight: 600;
    color: var(--fg);
  }
  .n {
    font-size: var(--text-xs);
    font-weight: 400;
    color: var(--fg-muted);
  }
  .rows {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow: hidden;
  }
  .rows li + li {
    border-top: 1px solid var(--line);
  }
  .row {
    display: grid;
    grid-template-columns: 7.5rem minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    min-height: 3.25rem;
    padding: var(--space-2-5, 0.625rem) var(--space-4);
    color: inherit;
    text-decoration: none;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  /* A room plate's frame sits on the bottom edge of its line, where text
     would leave air under its letters. The row gives that air back, so the
     hairline under a plate sits as far from it as from the date over it. */
  .row:has(.plate) {
    padding-bottom: calc(var(--space-2-5, 0.625rem) + var(--space-1));
  }
  .row.interactive:hover {
    background: var(--hover);
  }
  .row.interactive:focus-visible {
    outline-offset: -2px;
  }
  .date-col {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    font-size: var(--text-xs);
  }
  .day {
    font-weight: 600;
    color: var(--fg);
  }
  .time {
    color: var(--fg-muted);
  }
  .info {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.1875rem;
  }
  .top {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
    min-width: 0;
  }
  .course {
    font-size: var(--text-sm);
    font-weight: 500;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sub {
    row-gap: var(--space-1);
    font-size: var(--text-xs);
    color: var(--fg-muted);
  }
  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .plate {
    display: inline-flex;
    align-items: center;
    height: 1.125rem;
    padding: 0 0.3125rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    color: var(--fg);
    font: 500 var(--text-2xs) / 1 var(--font-mono);
    white-space: nowrap;
  }
  .when {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--text-xs);
    color: var(--fg-muted);
    white-space: nowrap;
  }
  .when.soon {
    color: var(--accent-ink);
    font-weight: 500;
  }
  @media (max-width: 38rem) {
    /* On a phone the exams sit on the page like the lists around them,
       not in a frame of their own. */
    /* They keep the list rhythm (see --list-row-space). The heading and
       each row's date are trimmed to their capitals and baseline, so the
       space round them is measured from their letters. */
    h2 {
      font-size: var(--text-base);
      line-height: 1;
      text-box: trim-both cap alphabetic;
    }
    .exams {
      gap: var(--list-break);
    }
    .rows {
      border: 0;
      border-radius: 0;
      background: none;
    }
    /* The date leads its row like a heading: closer to the exam it names
       than to the hairline above it. */
    .row {
      grid-template-columns: minmax(0, 1fr) auto;
      row-gap: var(--space-2);
      padding: var(--list-row-space) 0
        calc(var(--list-row-space) - var(--ink-air));
    }
    .row:has(.plate) {
      padding-bottom: var(--list-row-space);
    }
    .rows li:first-child .row {
      padding-top: 0;
    }
    .date-col {
      grid-column: 1 / -1;
      flex-direction: row;
      gap: var(--space-2);
      line-height: 1;
    }
    .date-col > span {
      text-box: trim-both cap alphabetic;
    }
  }
</style>
