<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import AttendanceRow from "$lib/workspace/presensi/AttendanceRow.svelte";
  import AttendanceState from "$lib/workspace/presensi/AttendanceState.svelte";
  import LatestMeetings from "$lib/workspace/presensi/LatestMeetings.svelte";
  import LiveCheckIn from "$lib/workspace/presensi/LiveCheckIn.svelte";
  import MeetingKey from "$lib/workspace/presensi/MeetingKey.svelte";
  import {
    latestMeetings,
    meetingStatus,
  } from "$lib/workspace/presensi/meetings";
  import {
    attendanceMinimum,
    attendedShare,
  } from "$lib/workspace/presensi/presensi";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * Where the student stands in every course, and beside it what was
   * recorded last. Each course has a page of its own with the rest; the
   * check-in stands above them all while a class has it open.
   */
  const ws = getWorkspace();
  const historyUrl = "https://mia.its.ac.id/presensi/riwayat";

  const courses = $derived(ws.attendanceCourses ?? []);
  const withMeetings = $derived(
    courses.map((course) => ({
      course,
      meetings: ws.meetings(String(course.id_kelas)),
    })),
  );
  const latest = $derived(latestMeetings(withMeetings, ws.today, 5));
  /** The courses that show marks, once a meeting of theirs is recorded. The
   *  key under the list explains those and nothing else. */
  const marked = $derived(
    withMeetings.filter(({ course }) => {
      const stats = ws.attendanceDetail(String(course.id_kelas))?.stats;
      return stats && attendedShare(stats).rate !== null;
    }),
  );
  const unrecorded = $derived(
    marked.some(({ meetings }) =>
      meetings?.some(
        (meeting) => meetingStatus(meeting, ws.today) === "unrecorded",
      ),
    ),
  );
</script>

{#snippet openInMia()}
  <Button
    href={historyUrl}
    target="_blank"
    rel="noopener noreferrer"
    iconRight="arrow-square-out"
    onclick={(event: MouseEvent) => ws.openExternal(event, historyUrl)}
    >{t("Open in MIA")}</Button
  >
{/snippet}

<PageHeader title={t("Presensi")} actions={ws.demo ? undefined : openInMia}>
  {#snippet context()}
    <span class="num"
      >{t("{minimum}% minimum", { minimum: attendanceMinimum })}</span
    >
    <span>{t("Excused & sick count")}</span>
  {/snippet}
</PageHeader>

<div class="page-body">
  <!-- With nothing to show yet, the failed state says the same and retries. -->
  {#if ws.attendanceCourses || ws.miaState === "failed"}
    <SyncNotices services={["attendance"]} />
  {/if}
  <LiveCheckIn />
  <AttendanceState>
    {#snippet waiting()}
      <div class="split">
        <div>
          <div>
            <section class="section">
              <header class="section-head"><h2>{t("Courses")}</h2></header>
              <RowSkeletons label={t("Loading courses")} count={8} />
            </section>
          </div>
          <aside>
            <section class="section">
              <header class="section-head">
                <h2>{t("Latest meetings")}</h2>
              </header>
              <RowSkeletons label={t("Loading attendance")} count={5} />
            </section>
          </aside>
        </div>
      </div>
    {/snippet}

    <div class="split">
      <div>
        <div>
          <section class="section" aria-labelledby="courses-title">
            <header class="section-head">
              <h2 id="courses-title">
                {t("Courses")}<span class="n num">{courses.length}</span>
              </h2>
              {#if ws.attendanceSummary}
                <p class="end num">{ws.attendanceSummary}</p>
              {/if}
            </header>
            <div class="rows">
              <ul>
                {#each courses as course, index (course.id_kelas)}
                  <li class="enter" style:--i={index}>
                    <AttendanceRow {course} />
                  </li>
                {/each}
              </ul>
              {#if marked.length}
                <div class="strip"><MeetingKey {unrecorded} /></div>
              {/if}
            </div>
          </section>
        </div>
        {#if latest.length}
          <aside><LatestMeetings meetings={latest} /></aside>
        {/if}
      </div>
    </div>
  </AttendanceState>
</div>

<style>
  /* No taller than the heading, so the frames of both columns start level. */
  .end {
    margin: 0;
    line-height: 1.2;
  }
  .rows > .strip {
    padding-block: var(--space-3);
  }
  /* A folded list has no marks to explain. */
  @container rows (max-width: 41.99rem) {
    .rows > .strip {
      display: none;
    }
  }
</style>
