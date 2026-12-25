<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import type { Message } from "$lib/i18n/messages";
  import MeetingMarks from "./MeetingMarks.svelte";
  import { statusLabels, type MeetingStatus } from "./meetings";

  /** What each kind of mark means, with how many there are of it when the
   *  marks are one course's. Not every semester has a meeting that nobody
   *  recorded, so that one is only named where it shows. */
  let {
    name,
    counts,
    unrecorded = false,
  }: {
    name?: string;
    counts?: Record<MeetingStatus, number>;
    /** Whether a list of courses has such a meeting; counts say it already. */
    unrecorded?: boolean;
  } = $props();

  const order: MeetingStatus[] = [
    "present",
    "excused",
    "sick",
    "absent",
    "unrecorded",
    "upcoming",
  ];
  const kinds = $derived(
    order.filter((status) =>
      status === "unrecorded"
        ? unrecorded || counts?.unrecorded
        : status !== "sick" || counts,
    ),
  );
  /** Excused and sick look alike, so without counts they share a line. */
  const label = (status: MeetingStatus): Message =>
    status === "excused" && !counts ? "Excused or sick" : statusLabels[status];
</script>

<div class={["key", { counted: counts }]}>
  {#each kinds as status (status)}
    <span class="kind">
      <MeetingMarks {name} marks={[{ number: 1, status }]} />
      {t(label(status))}
      {#if counts}<strong class="num">{counts[status]}</strong>{/if}
    </span>
  {/each}
</div>

<style>
  .key {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-6);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .kind {
    --columns: 1;
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  strong {
    color: var(--fg);
    font-weight: 600;
  }
  /* A phone has no room for one line, so they share two columns. */
  @media (max-width: 47.99rem) {
    .counted {
      display: grid;
      grid-template-columns: auto auto;
      column-gap: var(--space-8);
    }
    .counted strong {
      margin-inline-start: auto;
    }
  }
</style>
