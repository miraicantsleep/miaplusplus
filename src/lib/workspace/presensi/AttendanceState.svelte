<script lang="ts">
  import type { Snippet } from "svelte";
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /**
   * What stands in for the courses while they load or when MIA does not
   * answer, the same on every Presensi page. `children` shows once there
   * are courses.
   */
  let { waiting, children }: { waiting: Snippet; children: Snippet } = $props();
  const ws = getWorkspace();
  $effect(() => ws.ensureAttendance());
</script>

{#snippet retry()}
  <Button
    icon="arrows-clockwise"
    loading={ws.attendance.loading}
    onclick={() => ws.loadAttendance()}>{t("Try again")}</Button
  >
{/snippet}

{#if ws.attendanceCourses?.length}
  {@render children()}
{:else if ws.attendanceCourses}
  <EmptyState icon="user-check" title={t("No courses this semester")}>
    {t("MIA returned no classes for the current semester.")}
  </EmptyState>
{:else if ws.attendanceLoading}
  {@render waiting()}
{:else}
  <EmptyState
    icon="cloud-slash"
    title={t("Attendance is unavailable")}
    action={ws.miaState === "connected" ? retry : undefined}
  >
    {ws.miaState === "failed"
      ? t("Reconnect MIA to load your courses.")
      : serviceMessage(ws.attendance.error) ||
        t("MIA did not return your courses.")}
  </EmptyState>
{/if}
