<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import { SvelteSet } from "svelte/reactivity";
  import { slide } from "svelte/transition";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { localizedName } from "../classroom/course-names";
  import { miaDate, type Meeting } from "../data";
  import { dayLabel, formatDay } from "../display-format.svelte";
  import { meetingRuns, type MeetingStatus } from "./meetings";
  import { semesterMeetings } from "./presensi";
  import StatusText from "./StatusText.svelte";

  /**
   * Every meeting of a class: what was recorded for the student, and which
   * ones are still to come. Runs that need no look open in place.
   */
  let {
    meetings,
    today,
    planned,
  }: {
    meetings: Meeting[];
    today: string;
    /** Meetings the lecturers plan, when MIA says. */
    planned?: number;
  } = $props();

  const recorded = $derived(
    meetings.filter((meeting) => meeting.jenis_hadir).length,
  );
  const runs = $derived(meetingRuns(meetings, today));
  /** Runs shown in full, by their place in the list. */
  const open = new SvelteSet<number>();

  /** "5–8", or "" when MIA gave no numbers. */
  function numbers(run: Meeting[]): string {
    const [from, to] = [run[0], run.at(-1)!].map((item) => item.pertemuan_ke);
    return from == null || to == null ? "" : `${from}–${to}`;
  }
  /** "2 Nov – 23 Nov", from the dates MIA has for a run. */
  function dates(run: Meeting[]): string {
    const known = run.flatMap((item) => miaDate(item.tanggal) ?? []);
    return [...new Set([known[0], known.at(-1)])]
      .flatMap((date) =>
        date ? formatDay(date, { day: "numeric", month: "short" }) : [],
      )
      .join(" – ");
  }
</script>

{#snippet row(meeting: Meeting, status?: MeetingStatus)}
  {@const date = miaDate(meeting.tanggal)}
  {@const day = date ? dayLabel(date, today) : t("No date")}
  {@const topic = localizedName(
    locale.language,
    meeting.topik_kuliah,
    meeting.topik_kuliah_en,
  )}
  <div class="row">
    <span class="row-lead num">{meeting.pertemuan_ke ?? "–"}</span>
    <span class="row-title topic num">{topic || day}</span>
    {#if topic && date}
      <time class="row-sub num" datetime={date}>{day}</time>
    {/if}
    {#if status}<span class="row-end"><StatusText {status} /></span>{/if}
  </div>
{/snippet}

<section class="section" aria-labelledby="meetings-title">
  <header class="section-head">
    <h2 id="meetings-title">{t("Meetings")}</h2>
    <span class="end num"
      >{recorded}
      {t("recorded")}{planned
        ? t(" of {planned} planned", {
            planned: semesterMeetings(planned, meetings.length),
          })
        : ""}</span
    >
  </header>
  <ol class="rows">
    {#each runs as { status, meetings: run }, index (index)}
      <li>
        {#if run.length === 1}
          {@render row(run[0], status)}
        {:else}
          <button
            type="button"
            class="row"
            aria-expanded={open.has(index)}
            onclick={() => open.delete(index) || open.add(index)}
          >
            <span class="row-lead">{numbers(run)}</span>
            <span class="row-title num"
              >{status === "upcoming"
                ? t("{count} still to come", { count: run.length })
                : `${run.length} ${t("meetings")}`}
              <Icon name="caret-down" size={18} class="caret" /></span
            >
            {#if dates(run)}
              <span class="row-sub num">{dates(run)}</span>
            {/if}
            {#if status !== "upcoming"}
              <span class="row-end"><StatusText {status} /></span>
            {/if}
          </button>
          {#if open.has(index)}
            <ol
              transition:slide={{
                duration: prefersReducedMotion.current ? 0 : 180,
              }}
            >
              {#each run as meeting, place (place)}
                <!-- The row above already says these are to come. -->
                <li>
                  {@render row(
                    meeting,
                    status === "upcoming" ? undefined : status,
                  )}
                </li>
              {/each}
            </ol>
          {/if}
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  /* An opened run sits a shade back, so where it ends is plain. */
  ol ol {
    background: var(--surface-2);
  }
  ol ol > li {
    border-top: 1px solid var(--line);
  }
  .row {
    display: grid;
    gap: var(--space-0-5) var(--space-3);
  }
  /* A range is one word. With large letters it takes more than its column,
     and moves the topic over rather than running into it. */
  .row-lead {
    grid-area: lead;
    width: auto;
    min-width: calc(var(--keyline) - var(--space-3));
    white-space: nowrap;
  }
  .row-title {
    grid-area: topic;
  }
  .row-sub {
    grid-area: date;
    white-space: nowrap;
  }
  .row-end {
    grid-area: outcome;
    min-height: 0;
    font-size: var(--text-sm);
    line-height: 1.4;
  }
  /* A topic can be a whole paragraph; this much tells it from the others. */
  .topic {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  /* With room, a meeting is one line: the dates and the outcomes stand in
     columns. When a topic wraps, the rest stays level with its start. */
  @container rows (min-width: 42rem) {
    .row {
      --row-text: auto;
      grid-template-columns: auto minmax(0, 1fr) 8.5rem 7rem;
      grid-template-areas: "lead topic date outcome";
      align-items: baseline;
    }
  }
  /* Folded, the topic has a line to itself. With no topic the date is the
     name, and the outcome shares its line. */
  @container rows (max-width: 41.99rem) {
    .row {
      grid-template-columns: auto minmax(min-content, 1fr) auto;
      grid-template-areas: "lead topic topic" "lead date outcome";
    }
    /* Small enough for "13–16" to keep clear of the name. */
    .row-lead {
      font-size: var(--text-sm);
    }
    .row:not(:has(.row-sub)) {
      grid-template-areas: "lead topic outcome";
      align-items: baseline;
    }
  }
</style>
