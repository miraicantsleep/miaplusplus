<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { localizedName } from "../classroom/course-names";
  import { type Meeting } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";

  /**
   * Every planned meeting of a class: what was recorded for the student,
   * and which meetings are still to come.
   */
  let {
    meetings,
    today,
    planned,
  }: { meetings: Meeting[]; today: string; planned?: number } = $props();

  const labels: Record<string, { text: string; tone: string }> = $derived({
    H: { text: t("Present"), tone: "present" },
    I: { text: t("Excused"), tone: "excused" },
    S: { text: t("Sick"), tone: "sick" },
    A: { text: t("Absent"), tone: "absent" },
  });
  const recorded = $derived(meetings.filter((m) => m.jenis_hadir).length);
  let showAll = $state(false);
  const hasFoldable = $derived.by(() => {
    const keep = Math.max(0, recorded - 3);
    return meetings.some(
      (meeting, index) => meeting.jenis_hadir === "H" && index < keep,
    );
  });

  type Row =
    | { kind: "meeting"; meeting: Meeting; key: string }
    | { kind: "hidden"; meetings: Meeting[]; key: string };

  /**
   * Collapsed, older present meetings fold into one row per run, so the
   * numbering never jumps without saying what was left out.
   */
  const rows = $derived.by((): Row[] => {
    const out: Row[] = [];
    const keep = Math.max(0, recorded - 3);
    meetings.forEach((meeting, index) => {
      const key = String(meeting.pertemuan_ke ?? index);
      if (showAll || meeting.jenis_hadir !== "H" || index >= keep) {
        out.push({ kind: "meeting", meeting, key });
        return;
      }
      const last = out.at(-1);
      if (last?.kind === "hidden") last.meetings.push(meeting);
      else out.push({ kind: "hidden", meetings: [meeting], key: `h${key}` });
    });
    return out;
  });

  /** "5–8", or "5" for one, or "" when MIA gave no numbers. */
  function span(run: Meeting[]): string {
    const first = run[0].pertemuan_ke;
    const last = run.at(-1)?.pertemuan_ke;
    if (first == null || last == null) return "";
    return first === last ? String(first) : `${first}–${last}`;
  }
</script>

<div class="list">
  <h3>
    {t("Meetings")}
    <span class="head-right">
      {#if showAll && hasFoldable}
        <button
          type="button"
          class="link-button"
          onclick={() => (showAll = false)}
          >{t("Collapse earlier meetings")}</button
        >
      {/if}
      <span class="num"
        >{recorded}
        {t("recorded")}{planned
          ? t(" of {planned} planned", { planned })
          : ""}</span
      >
    </span>
  </h3>
  <ol>
    {#each rows as row (row.key)}
      {#if row.kind === "hidden"}
        {@const count = row.meetings.length}
        <li class="present folded">
          <span class="no range num">{span(row.meetings)}</span>
          <button
            type="button"
            class="topic link-button"
            onclick={() => (showAll = true)}
            >{t("Show")}
            {count}
            {count === 1 ? t("meeting") : t("meetings")}</button
          >
          <span class="status">{t("Present")}</span>
        </li>
      {:else}
        {@const meeting = row.meeting}
        {@const status = meeting.jenis_hadir
          ? labels[meeting.jenis_hadir]
          : undefined}
        {@const upcoming =
          !meeting.jenis_hadir &&
          (!meeting.tanggal || meeting.tanggal >= today)}
        <li class={status?.tone ?? (upcoming ? "upcoming" : "unrecorded")}>
          <span class="no num">{meeting.pertemuan_ke ?? "–"}</span>
          <span class="when num"
            >{meeting.tanggal
              ? formatDay(meeting.tanggal, { day: "numeric", month: "short" })
              : ""}</span
          >
          <span class="topic"
            >{localizedName(
              locale.language,
              meeting.topik_kuliah,
              meeting.topik_kuliah_en,
            )}</span
          >
          <span class="status"
            >{status?.text ??
              (upcoming ? t("Upcoming") : t("Not recorded"))}</span
          >
        </li>
      {/if}
    {/each}
  </ol>
</div>

<style>
  .list {
    display: grid;
    gap: var(--space-1-5);
  }
  h3 {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .head-right {
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-3);
  }
  ol {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 1.5rem 3.5rem minmax(0, 1fr) auto;
    align-items: baseline;
    gap: var(--space-2);
    padding: var(--space-1) 0;
    border-top: 1px solid var(--line);
    font-size: var(--text-sm);
  }
  li:first-child {
    border-top: 0;
  }
  .no,
  .when {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  /* A folded run has no date, so "1–12" takes both leading columns. */
  .range {
    grid-column: 1 / span 2;
    white-space: nowrap;
  }
  .topic {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status {
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .present .status {
    color: var(--success);
  }
  .excused .status,
  .sick .status,
  .upcoming .status,
  .unrecorded .status {
    color: var(--fg-muted);
  }
  .absent .status {
    color: var(--danger);
    font-weight: 600;
  }
  /* Upcoming meetings step back in ink, not opacity, so they keep AA contrast. */
  .upcoming {
    color: var(--fg-muted);
  }
</style>
