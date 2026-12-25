<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import type { AttendanceCourse } from "../data";
  import { getWorkspace } from "../workspace.svelte";
  import AllowanceText from "./AllowanceText.svelte";
  import { courseHref, courseStanding } from "./courses";
  import MeetingMarks from "./MeetingMarks.svelte";

  /**
   * One course on Presensi: how many more meetings the student may miss and
   * the share attended so far, with room also its semester meeting by
   * meeting.
   */
  let { course }: { course: AttendanceCourse } = $props();
  const ws = getWorkspace();
  const { totals, share, risk, marks } = $derived(courseStanding(ws, course));
</script>

<a class="row" href={courseHref(course)}>
  <span class="row-lead"><CourseTag name={course.nama_mk} /></span>
  <span class="row-main">
    <span class="row-title">{ws.attendanceName(course).title}</span>
    <span class="row-sub num">
      {#if course.is_wajib_presensi === false}
        {t("Attendance optional")}
      {:else if !share}
        {totals?.loading ? t("Loading…") : t("Totals unavailable")}
      {:else if share.rate === null}
        {t("Nothing recorded yet")}
      {:else if risk}
        <AllowanceText {risk} />
      {/if}
    </span>
  </span>
  {#if share && share.rate !== null}
    <span class="semester wide-only"
      ><MeetingMarks {marks} name={course.nama_mk} /></span
    >
    <span class="share num">
      <strong>{share.rate}%<span class="sr-only"> {t("attended")}</span></strong
      >
      <span class="wide-only"
        >{t("{attended} of {recorded}", {
          attended: share.attended,
          recorded: share.recorded,
        })}</span
      >
    </span>
  {/if}
</a>

<style>
  .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto 4.5rem;
    grid-template-areas: "lead main semester share";
    column-gap: var(--space-3);
  }
  .row-lead {
    grid-area: lead;
  }
  .row-main {
    grid-area: main;
  }
  .semester {
    display: grid;
    grid-area: semester;
    align-content: center;
    min-height: var(--row-text);
  }
  .share {
    display: grid;
    grid-area: share;
    align-content: center;
    gap: var(--space-0-5);
    min-height: var(--row-text);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    line-height: 1.4;
    text-align: end;
  }
  .share strong {
    color: var(--fg);
    font-size: var(--text-md);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.015em;
  }
  @container rows (max-width: 41.99rem) {
    .row {
      grid-template-columns: auto minmax(0, 1fr) auto;
      grid-template-areas: "lead main share";
    }
    .share strong {
      font-size: var(--text-base);
    }
  }
</style>
