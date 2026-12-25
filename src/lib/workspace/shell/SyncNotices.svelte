<script lang="ts">
  import { appNames } from "$lib/auth.svelte";
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import { readAt } from "../display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /**
   * What went wrong with the data this page shows: one notice for each
   * service, whatever part of it failed, with the one action that recovers
   * it. Services that failed for the same reason share one, as they do without
   * a connection. Data that loaded earlier stays visible.
   */
  type Service =
    | "classroom"
    | "materials"
    | "announcements"
    | "mia"
    | "skem"
    | "attendance"
    | "progress"
    | "history"
    | "week";
  let { services }: { services: Service[] } = $props();
  const ws = getWorkspace();

  type Part = {
    /** Empty while nothing is wrong with it. */
    error: string;
    /** When what is on screen was read; null for nothing, or not all of it. */
    updatedAt: number | null;
    busy: boolean;
    retry: () => unknown;
  };
  type Source = {
    error: string;
    updatedAt: number | null;
    loading: boolean;
    load: () => unknown;
  };
  function part(source: Source, own: Partial<Part> = {}): Part {
    return {
      error: source.error,
      updatedAt: source.updatedAt,
      busy: source.loading,
      retry: () => source.load(),
      ...own,
    };
  }

  function classroom(): Part[] {
    if (ws.classroom.error)
      return [
        part(ws.classroom, {
          busy: ws.classroomBusy,
          retry: () => ws.loadClassroom(),
        }),
      ];
    // Submission statuses and finished work are one job to the student.
    const failed = [ws.classroomSubmissions, ws.classroomFinished].filter(
      (source) => source.error,
    );
    if (!failed.length) return [];
    return [
      {
        error:
          failed.length > 1
            ? t(
                "Some submission statuses and finished work could not be loaded.",
              )
            : failed[0].error,
        updatedAt: oldest(failed),
        busy: ws.classroomBusy,
        retry: () => ws.retryClassroomDetails(),
      },
    ];
  }

  function mia(): Part[] {
    const has = (service: Service) => services.includes(service);
    // Totals and grades can fail alone in an answer that did arrive; what is
    // on screen is then older than that answer.
    return [
      has("mia") && part(ws.timetable),
      has("attendance") &&
        part(ws.attendance, {
          error:
            ws.attendance.error ||
            (ws.incompleteAttendance
              ? t("Attendance totals are incomplete.")
              : ""),
          updatedAt: ws.attendance.error ? ws.attendance.updatedAt : null,
          retry: () => ws.loadAttendance(),
        }),
      has("progress") && part(ws.academicProgress),
      has("history") &&
        part(ws.record, {
          error: ws.historyError,
          updatedAt: ws.record.error ? ws.record.updatedAt : null,
        }),
      has("week") && part(ws.week),
    ].filter((part) => part !== false);
  }

  function oldest(parts: { updatedAt: number | null }[]) {
    const times = parts
      .map((part) => part.updatedAt)
      .filter((time) => time !== null);
    return times.length ? Math.min(...times) : null;
  }

  /** What each of them puts on the page, for how old that is. */
  const sources: Record<Service, Source[]> = {
    classroom: [ws.classroom, ws.classroomSubmissions, ws.classroomFinished],
    materials: [ws.materials],
    announcements: [ws.announcements],
    mia: [ws.timetable],
    attendance: [ws.attendance],
    progress: [ws.academicProgress],
    history: [ws.record],
    week: [ws.week],
    skem: [ws.skem],
  };
  const ofClassroom: Service[] = ["classroom", "materials", "announcements"];
  const shown = $derived({
    classroom: services.some((service) => ofClassroom.includes(service)),
    mia: services.some(
      (service) => !ofClassroom.includes(service) && service !== "skem",
    ),
    kemahasiswaan: services.includes("skem") && ws.skemRequired !== false,
  });
  const states = $derived({
    classroom: ws.classroomState,
    mia: ws.miaState,
    kemahasiswaan: ws.skemState,
  });
  const parts = { classroom, mia, kemahasiswaan: () => [part(ws.skem)] };

  type Problem = {
    error: string;
    /** When what is still on screen was read. */
    updatedAt: number | null;
    action: string;
    busy: boolean;
    retry: () => void;
  };
  const problems = $derived.by((): Problem[] => {
    if (ws.demo) return [];
    if (ws.auth.offline) {
      const { message } = ws.auth.status;
      // Without a reason ITS has only not answered yet.
      if (!message) return [];
      return [
        {
          error: serviceMessage(message),
          updatedAt: oldest(services.flatMap((service) => sources[service])),
          action: t("Try again"),
          busy: ws.auth.busy,
          retry: () => ws.reconnect(),
        },
      ];
    }
    return (["classroom", "mia", "kemahasiswaan"] as const).flatMap((app) => {
      if (!shown[app]) return [];
      const service = appNames[app];
      if (states[app] === "failed")
        return {
          error: t(
            "{service} needs to reconnect before this page can update.",
            { service },
          ),
          updatedAt: null,
          action: t("Reconnect"),
          busy: ws.auth.busy || ws.connecting,
          retry: () => ws.reconnect(),
        };
      const failed = parts[app]().filter((part) => part.error);
      if (!failed.length) return [];
      const reasons = new Set(failed.map((part) => serviceMessage(part.error)));
      const error =
        reasons.size === 1
          ? [...reasons][0]
          : t("Some data from {service} could not be loaded.", { service });
      return {
        error,
        updatedAt: oldest(failed),
        action: t("Try again"),
        busy: failed.some((part) => part.busy),
        retry: () => failed.forEach((part) => part.retry()),
      };
    });
  });

  const notices = $derived.by(() => {
    const byReason = new Map<string, Problem>();
    for (const problem of problems) {
      const same = byReason.get(problem.error);
      byReason.set(
        problem.error,
        same
          ? {
              ...problem,
              updatedAt: oldest([same, problem]),
              busy: same.busy || problem.busy,
              retry: () => {
                same.retry();
                problem.retry();
              },
            }
          : problem,
      );
    }
    return [...byReason.values()];
  });
</script>

{#if notices.length}
  <div class="notices">
    {#each notices as notice (notice.error)}
      <Notice tone="warning">
        {notice.updatedAt === null
          ? notice.error
          : t("{error} Showing data from {time}.", {
              error: notice.error,
              time: readAt(notice.updatedAt, ws.today),
            })}
        {#snippet action()}
          <Button
            size="sm"
            variant="secondary"
            icon="arrows-clockwise"
            loading={notice.busy}
            onclick={notice.retry}>{notice.action}</Button
          >
        {/snippet}
      </Notice>
    {/each}
  </div>
{/if}

<style>
  .notices {
    display: grid;
    gap: var(--space-2);
  }
</style>
