<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import AllowanceText from "../presensi/AllowanceText.svelte";
  import { courseHref } from "../presensi/courses";
  import { byRisk } from "../presensi/presensi";
  import { getWorkspace } from "../workspace.svelte";

  /** Presensi in one line, then the courses that have run out of absences or
   *  are about to. */
  const ws = getWorkspace();
  $effect(() => ws.ensureAttendance());

  const closest = $derived(
    byRisk(ws.attendanceRisks)
      .filter(({ risk }) => risk.state !== "safe")
      .slice(0, 3),
  );
</script>

<section class="section" aria-labelledby="attendance-title">
  <header class="section-head">
    <h2 id="attendance-title">{t("Presensi")}</h2>
    <a class="more" href="/presensi"
      >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
    >
  </header>
  {#if !ws.attendanceSummary && ws.attendanceLoading}
    <RowSkeletons flat label={t("Loading attendance")} count={3} />
  {:else}
    <p class="summary num">
      {ws.attendanceSummary ??
        (ws.attendance.error || ws.miaState === "failed"
          ? t("Attendance totals are unavailable.")
          : ws.incompleteAttendance
            ? t("Attendance totals are incomplete.")
            : t("No attendance recorded yet this semester."))}
    </p>
    {#if closest.length}
      <ul class="rows flat">
        {#each closest as { course, risk }, index (course.id_kelas)}
          <li class="enter" style:--i={index}>
            <a class="row" href={courseHref(course)}>
              <span class="row-lead"
                ><CourseTag name={course.nama_mk} size="sm" /></span
              >
              <span class="row-main">
                <span class="row-title">{ws.attendanceName(course).title}</span>
                <span class="row-sub left num"><AllowanceText {risk} /></span>
              </span>
            </a>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

<style>
  .summary {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .left {
    font-size: var(--text-xs);
    font-weight: 500;
  }
</style>
