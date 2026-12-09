<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import {
    allowanceText,
    attendanceMinimum,
    byRisk,
  } from "../presensi/presensi";
  import { getWorkspace } from "../workspace.svelte";

  /** The required courses closest to the attendance minimum. */
  const ws = getWorkspace();
  $effect(() => ws.ensureAttendance());

  const closest = $derived(byRisk(ws.attendanceRisks).slice(0, 3));
  const below = $derived(
    ws.attendanceRisks.filter((item) => item.risk.state === "over").length,
  );
  const close = $derived(
    ws.attendanceRisks.filter(
      (item) => item.risk.state === "watch" || item.risk.state === "risk",
    ).length,
  );
  const courses = (n: number) => `${n} ${n === 1 ? t("course") : t("courses")}`;
  /** The fewest absences any course still allows (two or more when safe). */
  const fewestLeft = $derived(
    Math.min(...ws.attendanceRisks.map((item) => item.risk.allowance)),
  );

  /**
   * Courses that can no longer reach the minimum, then those with one
   * absence or none left. The minimum is a share of planned meetings, so
   * the summary speaks in absences left, never a bare percentage.
   */
  const summary = $derived.by(() => {
    if (below && close)
      return t("{below} below {attendanceMinimum}% · {close} at limit", {
        below: courses(below),
        close: courses(close),
        attendanceMinimum,
      });
    if (below)
      return t("{below} below {attendanceMinimum}%", {
        below: courses(below),
        attendanceMinimum,
      });
    if (close)
      return t("{close} near {attendanceMinimum}% limit", {
        close: courses(close),
        attendanceMinimum,
      });
    return t("At least {count} absences left in every course", {
      count: fewestLeft,
    });
  });
  const loading = $derived(
    !ws.demo &&
      !ws.attendance.data &&
      !ws.attendance.error &&
      ws.miaState !== "failed",
  );
</script>

<section class="block" aria-labelledby="attendance-title">
  <header class="block-head">
    <h2 id="attendance-title">{t("Attendance")}</h2>
    <a class="more" href="/presensi"
      >{t("Presensi")} <Icon name="arrow-right" size={12} class="nudge" /></a
    >
  </header>
  {#if loading}
    <div class="rows" role="status" aria-label={t("Loading attendance")}>
      {#each [76, 60, 68] as width (width)}
        <span class="skeleton" style="width: {width}%; height: 0.875rem"></span>
      {/each}
    </div>
  {:else if !closest.length}
    <p class="quiet">
      {ws.attendance.error || ws.miaState === "failed"
        ? t("Attendance totals are unavailable.")
        : ws.incompleteAttendance
          ? t("Attendance totals are incomplete.")
          : t("No attendance recorded yet this semester.")}
    </p>
  {:else}
    <p class="summary">{summary}</p>
    <ul>
      {#each closest as { course, risk } (course.id_kelas)}
        <li class={risk.state}>
          <a class="watch-row" href={`/presensi?course=${course.id_kelas}`}>
            <CourseTag name={course.nama_mk} size="sm" />
            <span class="text">
              <span class="name">{ws.attendanceName(course).title}</span>
              <span class="left num"
                >{allowanceText(risk, locale.language)}</span
              >
            </span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .rows {
    display: grid;
    gap: var(--space-2);
  }
  .quiet,
  .summary {
    margin: 0 0 var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  ul {
    display: grid;
    gap: var(--space-0-5);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  /* The allowance sits under the name, so the name keeps the line. */
  .watch-row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: var(--space-2);
    width: calc(100% + var(--row-inset) * 2);
    margin-inline: calc(var(--row-inset) * -1);
    padding: var(--space-1-5) var(--row-inset);
    border-radius: var(--radius-sm);
    color: var(--fg);
    font-size: var(--text-sm);
    text-decoration: none;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .watch-row:hover {
    background: var(--hover);
  }
  .watch-row :global(.tag) {
    margin-top: var(--space-0-5);
  }
  .text {
    display: grid;
    min-width: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .left {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .watch .left {
    color: var(--warning);
  }
  /* No absences left is a warning; only a minimum out of reach is danger. */
  .risk .left {
    color: var(--warning);
    font-weight: 600;
  }
  .over .left {
    color: var(--danger);
    font-weight: 600;
  }
</style>
