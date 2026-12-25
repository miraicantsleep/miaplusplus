<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import ExamList from "$lib/workspace/schedule/ExamList.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /** Every exam and special session still to come, day by day. */
  const ws = getWorkspace();
  // The same as Schedule asks for, so the page also works opened by itself.
  $effect(() => ws.ensureAttendance());
  $effect(() => ws.ensureTeachingWeek());

  const loading = $derived(
    ws.classesLoading ||
      ws.deadlinesLoading ||
      ws.classroomDetailsLoading ||
      ws.attendanceLoading,
  );
  const complete = $derived(ws.calendarReady && !!ws.attendanceCourses);
</script>

<PageHeader
  title={t("Exams")}
  back={{ href: "/schedule", label: t("Schedule") }}
/>

<div class="page-body">
  <SyncNotices services={["classroom", "mia", "attendance"]} />

  {#if ws.exams.length}
    <ExamList exams={ws.exams} />
  {:else if loading}
    <RowSkeletons label={t("Loading exams")} />
  {:else}
    <EmptyState icon="calendar-check" title={t("No exams coming up")}>
      {complete
        ? t(
            "Dated exams and special sessions from MIA, Presensi and Classroom show up here.",
          )
        : t("Some services have not loaded, so an exam may be missing here.")}
    </EmptyState>
  {/if}
</div>
