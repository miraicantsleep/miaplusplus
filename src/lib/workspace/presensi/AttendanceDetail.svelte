<script lang="ts">
  import { untrack } from "svelte";
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import CountUp from "$lib/components/ui/CountUp.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import type { AttendanceCourse } from "../data";
  import { getWorkspace } from "../workspace.svelte";
  import AllowanceText from "./AllowanceText.svelte";
  import AttendanceSkeleton from "./AttendanceSkeleton.svelte";
  import { courseStanding } from "./courses";
  import MeetingKey from "./MeetingKey.svelte";
  import MeetingMarks from "./MeetingMarks.svelte";
  import type { MeetingStatus } from "./meetings";
  import { attendanceMinimum } from "./presensi";

  /**
   * Where one course stands: how many more meetings the student may miss,
   * then the share attended so far and what it is made of. A class with
   * optional attendance has no minimum, so it leads with the share.
   */
  let { course }: { course: AttendanceCourse } = $props();
  const ws = getWorkspace();
  const id = $derived(String(course.id_kelas));
  const { totals, stats, share, risk, marks } = $derived(
    courseStanding(ws, course),
  );

  $effect(() => {
    const target = id;
    if (!ws.attendance.loading)
      untrack(() => void ws.loadAttendanceDetail(target));
  });

  const count = (status: MeetingStatus) =>
    marks.filter((mark) => mark.status === status).length;
  /** Only what asking again can fix; the page says when MIA is not there. */
  const error = $derived(
    ws.miaState === "connected" && serviceMessage(totals?.error ?? ""),
  );
</script>

{#snippet attended(rate: number)}
  <CountUp value={rate} />{t("% attended")}
{/snippet}

{#if error}
  <Notice>
    {error}
    {#if stats}{t("Showing the last successful totals.")}{/if}
    {#snippet action()}
      <Button
        size="sm"
        icon="arrows-clockwise"
        disabled={ws.attendance.loading}
        onclick={() => ws.loadAttendanceDetail(id, true)}
        >{t("Try again")}</Button
      >
    {/snippet}
  </Notice>
{/if}
{#if share}
  {@const recorded = t(
    share.recorded === 1
      ? "{attended} of {recorded} recorded meeting"
      : "{attended} of {recorded} recorded meetings",
    { attended: share.attended, recorded: share.recorded },
  )}
  <section class="panel standing" aria-labelledby="standing-title">
    <div>
      <h2 id="standing-title" class="num">
        {#if risk}<AllowanceText {risk} />
        {:else if share.rate === null}{t("Nothing recorded yet")}
        {:else}{@render attended(share.rate)}{/if}
      </h2>
      {#if risk}
        <p class="under facts num">
          <span
            >{t("Need {required} of {planned} meetings for {minimum}%", {
              minimum: attendanceMinimum,
              required: risk.required,
              planned: risk.planned,
            })}</span
          >
          {#if share.rate === null}<span>{t("Nothing recorded yet")}</span>{/if}
        </p>
      {:else if share.rate !== null}
        <p class="under num">{recorded}</p>
      {/if}
    </div>
    {#if share.rate !== null}
      <div class="attended">
        {#if risk}
          <p class="share num">
            <strong>{@render attended(share.rate)}</strong>
            <span>{recorded}</span>
          </p>
        {/if}
        <MeetingMarks {marks} name={course.nama_mk} card />
        <MeetingKey
          name={course.nama_mk}
          counts={{
            present: stats?.hadir ?? 0,
            excused: stats?.izin ?? 0,
            sick: stats?.sakit ?? 0,
            absent: stats?.alpa ?? 0,
            unrecorded: count("unrecorded"),
            upcoming: count("upcoming"),
          }}
        />
      </div>
    {/if}
  </section>
{:else if ws.miaState === "failed"}
  <div class="panel">
    <EmptyState
      icon="cloud-slash"
      title={t("Connect MIA to load attendance totals.")}
      compact
    />
  </div>
{:else if !error}
  <AttendanceSkeleton />
{/if}

<style>
  .standing {
    display: grid;
    gap: var(--space-6);
  }
  h2 {
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: 600;
    line-height: 1.12;
    letter-spacing: -0.025em;
  }
  p {
    margin: 0;
  }
  .under {
    margin-top: var(--space-2);
    color: var(--fg-muted);
  }
  .attended {
    display: grid;
    gap: var(--space-4);
  }
  .share {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 0 var(--space-3);
    color: var(--fg-muted);
  }
  .share strong {
    color: var(--fg);
    font-size: var(--text-md);
    font-weight: 600;
  }
  /* On a phone the count goes under the share, not beside it. */
  @media (max-width: 47.99rem) {
    h2 {
      font-size: var(--text-xl);
    }
    .share {
      display: grid;
    }
  }
</style>
