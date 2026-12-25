<script lang="ts">
  import { formatDay, longDate } from "../display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { examCountdown } from "./exam-text";
  import ExamRow from "./ExamRow.svelte";
  import { examSoon, type ExamItem } from "./exams";

  /** Exams and special sessions day by day, each day with how long there is
   *  to go; within three days that is in the accent. */
  let {
    exams,
    nested = false,
  }: {
    exams: ExamItem[];
    /** Under a heading of its own, as on the schedule. */
    nested?: boolean;
  } = $props();
  const ws = getWorkspace();

  const days = $derived.by(() => {
    const map = new Map<string, ExamItem[]>();
    for (const exam of exams)
      map.set(exam.date, [...(map.get(exam.date) ?? []), exam]);
    return [...map];
  });
</script>

<div class="rows">
  {#each days as [day, items] (day)}
    <section aria-labelledby="exams-{day}">
      <svelte:element this={nested ? "h3" : "h2"} class="band" id="exams-{day}">
        <span class="num">{formatDay(day, longDate)}</span>
        <span class={["end num", { soon: examSoon(day, ws.today) }]}
          >{examCountdown(day, ws.today)}</span
        >
      </svelte:element>
      <ul>
        {#each items as exam (exam.id)}
          <li><ExamRow {exam} /></li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<style>
  /* The date wraps before the days left do. */
  .band .end {
    flex: none;
  }
  .band .soon {
    color: var(--accent-ink);
    font-weight: 500;
  }
  /* As wide as this list is, a long room stays on one line. */
  @container rows (min-width: 52rem) {
    section {
      --room-column: 12rem;
    }
  }
</style>
