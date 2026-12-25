<script lang="ts">
  import { page } from "$app/state";
  import { t } from "$lib/i18n/locale.svelte";
  import CourseSwitcher from "$lib/components/course/CourseSwitcher.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import AttendanceDetail from "$lib/workspace/presensi/AttendanceDetail.svelte";
  import AttendanceSkeleton from "$lib/workspace/presensi/AttendanceSkeleton.svelte";
  import AttendanceState from "$lib/workspace/presensi/AttendanceState.svelte";
  import ClassInfo from "$lib/workspace/presensi/ClassInfo.svelte";
  import { classUrl } from "$lib/workspace/data";
  import {
    classInfo,
    courseHref,
    switcherCourses,
  } from "$lib/workspace/presensi/courses";
  import MeetingList from "$lib/workspace/presensi/MeetingList.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * One course's attendance: how much room is left and every meeting, and
   * beside them when the class meets.
   */
  const ws = getWorkspace();
  const course = $derived(
    ws.attendanceCourses?.find(
      (item) => String(item.id_kelas) === page.params.course,
    ),
  );
  const name = $derived(course && ws.attendanceName(course));
  const facts = $derived(
    [
      name?.code,
      course?.is_wajib_presensi === false && t("Attendance optional"),
    ].filter((fact) => !!fact),
  );
  const meetings = $derived(course && ws.meetings(String(course.id_kelas)));
  const info = $derived(course && classInfo(ws, course));
  const informed = $derived(!!(info?.weekly.length || info?.lecturers.length));
</script>

{#snippet heading()}
  <CourseSwitcher
    current={course ? courseHref(course) : ""}
    courses={switcherCourses(ws)}
  />
{/snippet}
{#snippet openInMia()}
  {#if course}
    {@const url = classUrl(course)}
    <Button
      href={url}
      target="_blank"
      rel="noopener noreferrer"
      iconRight="arrow-square-out"
      onclick={(event: MouseEvent) => ws.openExternal(event, url)}
      >{t("Open class in MIA")}</Button
    >
  {/if}
{/snippet}

{#snippet retry()}
  <Button
    size="sm"
    icon="arrows-clockwise"
    loading={ws.attendance.loading}
    onclick={() => ws.loadAttendance()}>{t("Try again")}</Button
  >
{/snippet}

<PageHeader
  title={name?.title ?? t("Presensi")}
  pending={!ws.attendanceCourses && ws.attendanceLoading}
  back={{ href: "/presensi", label: t("Presensi") }}
  heading={course ? heading : undefined}
  actions={course && !ws.demo ? openInMia : undefined}
>
  {#snippet context()}
    {#each facts as fact (fact)}<span>{fact}</span>{/each}
  {/snippet}
</PageHeader>

<div class="page-body">
  {#if ws.miaState === "failed" || (ws.attendanceCourses && ws.attendance.error)}
    <SyncNotices services={["attendance"]} />
  {/if}
  <AttendanceState>
    {#snippet waiting()}
      <div class="split">
        <div>
          <div>
            <AttendanceSkeleton />
            <section class="section">
              <header class="section-head"><h2>{t("Meetings")}</h2></header>
              <RowSkeletons label={t("Loading attendance")} count={5} />
            </section>
          </div>
          <aside>
            <section class="section">
              <header class="section-head">
                <h2>{t("About this class")}</h2>
              </header>
              <RowSkeletons label={t("Loading schedule")} count={2} />
            </section>
          </aside>
        </div>
      </div>
    {/snippet}

    {#if course}
      <div class="split">
        <div>
          <div>
            <AttendanceDetail {course} />
            {#if meetings?.length}
              <MeetingList
                {meetings}
                today={ws.today}
                planned={ws.plannedMeetings(String(course.id_kelas))}
              />
            {:else if meetings === null}
              <section class="section" aria-labelledby="meetings-title">
                <header class="section-head">
                  <h2 id="meetings-title">{t("Meetings")}</h2>
                </header>
                <div class="panel">
                  <EmptyState
                    icon="cloud-slash"
                    title={t("This class's meetings could not be loaded.")}
                    action={ws.miaState === "connected" ? retry : undefined}
                    compact
                  />
                </div>
              </section>
            {/if}
          </div>
          {#if info && informed}
            <aside><ClassInfo {...info} /></aside>
          {/if}
        </div>
      </div>
    {:else}
      <EmptyState icon="user-check" title={t("Course not found")}>
        {t("This class is not on your current Presensi list.")}
        {#snippet action()}
          <Button href="/presensi">{t("Back to Presensi")}</Button>
        {/snippet}
      </EmptyState>
    {/if}
  </AttendanceState>
</div>
