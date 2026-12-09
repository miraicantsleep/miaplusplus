<script lang="ts">
  import { locale, serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { untrack } from "svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import { courseKey } from "$lib/components/course/key";
  import CountUp from "$lib/components/ui/CountUp.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { type AttendanceCourse } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import MeetingList from "./MeetingList.svelte";
  import {
    allowanceText,
    attendanceMinimum,
    attendanceRisk,
    attendedShare,
    plannedMeetings,
  } from "./presensi";

  /** One course's attendance totals, its weekly meetings and MIA links. */
  let { course }: { course: AttendanceCourse } = $props();
  const ws = getWorkspace();
  const id = $derived(String(course.id_kelas));
  const detail = $derived(ws.attendanceDetail(id));
  const stats = $derived(detail?.stats);

  $effect(() => {
    const target = id;
    if (!ws.attendance.loading)
      untrack(() => void ws.loadAttendanceDetail(target));
  });

  const parts = $derived.by(() => {
    if (!stats) return [];
    return [
      {
        key: "hadir",
        label: t("Present"),
        value: stats.hadir ?? 0,
        tone: "present",
      },
      {
        key: "izin",
        label: t("Excused"),
        value: stats.izin ?? 0,
        tone: "excused",
      },
      { key: "sakit", label: t("Sick"), value: stats.sakit ?? 0, tone: "sick" },
      {
        key: "alpa",
        label: t("Absent"),
        value: stats.alpa ?? 0,
        tone: "absent",
      },
    ];
  });
  const total = $derived(parts.reduce((sum, part) => sum + part.value, 0));
  const share = $derived(stats ? attendedShare(stats) : null);
  const classMeetings = $derived(ws.meetings(id));
  /** The lecturers' plan, never fewer than the meetings already opened. */
  const plan = $derived.by(() => {
    const planned = ws.plannedMeetings(id);
    return planned ? Math.max(planned, classMeetings?.length ?? 0) : undefined;
  });
  const risk = $derived(
    stats && course.is_wajib_presensi !== false
      ? attendanceRisk(stats, attendanceMinimum, { planned: plan })
      : null,
  );
  const meetings = $derived(
    ws.classes
      .filter(
        (event) =>
          courseKey(event.sourceCourse ?? event.title) ===
          courseKey(course.nama_mk),
      )
      .filter(
        (event, index, list) =>
          list.findIndex(
            (other) =>
              formatDay(other.date, { weekday: "long" }) ===
                formatDay(event.date, { weekday: "long" }) &&
              other.time === event.time,
          ) === index,
      ),
  );
  const classUrl = $derived(
    `https://mia.its.ac.id/presensi/detail?id_kelas=${encodeURIComponent(id)}&is_riwayat=1`,
  );
</script>

<div class="detail">
  {#if stats}
    <div class="summary">
      <p class="rate">
        {#if share?.rate != null}
          <strong class="num"
            ><CountUp value={share.rate} />{t("% attended")}</strong
          >
          <span class="of num"
            >{t(
              share.recorded === 1
                ? "{attended} of {recorded} recorded meeting"
                : "{attended} of {recorded} recorded meetings",
              { attended: share.attended, recorded: share.recorded },
            )}</span
          >
        {:else}<span class="of">{t("No meetings recorded yet.")}</span>{/if}
      </p>
      {#if risk}
        <p class={["allowance", risk.state]}>
          <strong class="num">{allowanceText(risk, locale.language)}</strong>
          <span class="of num"
            >{t("Need {required} of {planned} meetings for {minimum}%", {
              minimum: attendanceMinimum,
              required: risk.required,
              planned: Math.max(plan ?? plannedMeetings, risk.recorded),
            })}</span
          >
        </p>
      {/if}
      {#if total}
        <div class="bar" aria-hidden="true">
          {#each parts as part (part.key)}
            {#if part.value}<span
                class={[part.tone, "grow-x"]}
                style:flex-grow={part.value}
              ></span>{/if}
          {/each}
        </div>
      {/if}
      <dl class="legend">
        {#each parts as part (part.key)}
          <div>
            <dt>
              <span class={["key", part.tone]} aria-hidden="true"
              ></span>{part.label}
            </dt>
            <dd class="num">{stats[part.key as keyof typeof stats] ?? "—"}</dd>
          </div>
        {/each}
      </dl>
    </div>
  {:else if !detail?.error && !ws.demo && ws.miaState === "connected"}
    <div
      class="summary"
      role="status"
      aria-label={t("Loading attendance totals")}
    >
      <span class="skeleton" style="width: 6rem; height: 1.75rem"></span>
      <span class="skeleton" style="width: 100%; height: 0.5rem"></span>
      <span class="skeleton" style="width: 80%; height: 1rem"></span>
    </div>
  {:else if !detail?.error}
    <p class="state">{t("Connect MIA to load attendance totals.")}</p>
  {/if}
  {#if detail?.error}
    <div class="state">
      <p>{serviceMessage(detail.error)}</p>
      {#if stats}<p>{t("Showing the last successful totals.")}</p>{/if}
      {#if ws.miaState === "connected"}
        <Button
          size="sm"
          variant="secondary"
          icon="arrows-clockwise"
          disabled={ws.attendance.loading}
          onclick={() => ws.loadAttendanceDetail(id, true)}
          >{t("Try again")}</Button
        >
      {/if}
    </div>
  {/if}

  {#if classMeetings?.length}
    <MeetingList meetings={classMeetings} today={ws.today} planned={plan} />
  {/if}

  {#if meetings.length}
    <div class="meetings">
      <h3>{t("Meets")}</h3>
      <ul>
        {#each meetings as event (event.id)}
          <li class="num">
            <span>{formatDay(event.date, { weekday: "long" })}</span>
            <span>{event.time}{event.endTime ? `–${event.endTime}` : ""}</span>
            {#if event.location}<span class="plate">{event.location}</span>{/if}
          </li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if !ws.demo}
    <div class="links">
      <a
        href={classUrl}
        target="_blank"
        rel="noopener noreferrer"
        onclick={(event) => ws.openExternal(event, classUrl)}
        >{t("Open class in MIA")} <Icon name="arrow-square-out" size={14} /></a
      >
    </div>
  {/if}
</div>

<style>
  .detail {
    display: grid;
    gap: var(--space-5);
  }
  .summary {
    display: grid;
    gap: var(--space-3);
  }
  .rate {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
  }
  .rate strong {
    font-size: var(--text-md);
    font-weight: 600;
  }
  .of {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .allowance {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-2);
    margin: 0;
    font-size: var(--text-sm);
  }
  .allowance strong {
    font-weight: 600;
  }
  .allowance.watch strong {
    color: var(--warning);
  }
  .allowance.risk strong,
  .allowance.over strong {
    color: var(--danger);
  }
  .bar {
    display: flex;
    gap: 2px;
    height: 0.5rem;
    overflow: hidden;
    border-radius: var(--radius-pill);
  }
  .bar span {
    flex-basis: 0;
    min-width: 0.25rem;
  }
  .present {
    background: var(--success);
  }
  /* Colour marks what moves the minimum: present and absent. Excused and
     sick count as attended, so they stay neutral, told apart by tone. */
  .excused {
    background: var(--fg-faint);
  }
  .sick {
    background: var(--fg-muted);
  }
  .absent {
    background: var(--danger);
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-5);
    margin: 0;
  }
  .legend div {
    display: flex;
    align-items: baseline;
    gap: var(--space-1-5);
  }
  dt {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .key {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: var(--radius-2xs);
  }
  dd {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .state {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .state p {
    margin: 0;
  }
  h3 {
    margin: 0 0 var(--space-1-5);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .meetings ul {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .meetings li {
    display: grid;
    grid-template-columns: minmax(4.5rem, 6rem) minmax(5.5rem, 7rem) auto;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    font-size: var(--text-sm);
  }
  .plate {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    height: 1.25rem;
    padding: 0 0.375rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    font: 500 var(--text-xs) / 1 var(--font-mono);
  }
  .links a {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--fg);
    font-size: var(--text-sm);
    font-weight: 500;
    text-decoration: underline;
    text-decoration-color: var(--line-strong);
    text-underline-offset: 0.2em;
  }
  .links a:hover {
    text-decoration-color: currentColor;
  }
  @media (forced-colors: active) {
    .bar span,
    .key {
      forced-color-adjust: none;
      background: CanvasText;
    }
  }
</style>
