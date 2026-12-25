<script lang="ts">
  import { lineStyle } from "$lib/components/course/courses.svelte";
  import type { MeetingMark } from "./meetings";

  /**
   * A course's semester with a mark for each meeting: filled once attended,
   * in the course's colour or grey when excused or sick, a red outline when
   * missed, a grey one when nobody recorded it, and faint while still to
   * come. As a card, each mark carries its number, like a stamp. The text
   * beside it says the same in words.
   */
  let {
    marks,
    name,
    card = false,
  }: {
    marks: MeetingMark[];
    /** The course, for its colour; without one, attended is plain ink. */
    name?: string;
    card?: boolean;
  } = $props();
</script>

<span
  class={["marks", { card, "course-tone": name }]}
  style={name && lineStyle(name)}
  aria-hidden="true"
>
  {#each marks as { number, status }, index (index)}
    <span class={status}
      >{#if card}{number}{/if}</span
    >
  {/each}
</span>

<style>
  /* A semester is sixteen meetings, so every course's marks share one set
     of columns. The key asks for a single one through --columns. */
  .marks {
    display: grid;
    grid-template-columns: repeat(var(--columns, 16), 0.4375rem);
    grid-auto-rows: 1.375rem;
    gap: 0.1875rem;
  }
  .marks > span {
    border-radius: 0.1875rem;
    background: var(--course-solid, var(--fg));
  }
  .marks > :is(.excused, .sick) {
    background: var(--fg-muted);
  }
  .marks > .absent {
    background: none;
    box-shadow: inset 0 0 0 1.5px var(--danger);
  }
  .marks > .unrecorded {
    background: none;
    box-shadow: inset 0 0 0 1.5px var(--fg-faint);
  }
  /* A tint of the text, so it still shows on a row under the pointer. */
  .marks > .upcoming {
    background: color-mix(in oklch, var(--fg) 12%, transparent);
  }

  .card {
    grid-template-columns: repeat(16, minmax(0, 1fr));
    grid-auto-rows: 2.5rem;
    gap: var(--space-1-5);
  }
  .card > span {
    display: grid;
    place-items: center;
    border-radius: var(--radius-sm);
    color: var(--cs-on);
    font-size: var(--text-xs);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .card > :is(.excused, .sick) {
    color: var(--bg);
  }
  .card > .absent {
    color: var(--danger);
  }
  .card > :is(.upcoming, .unrecorded) {
    color: var(--fg-muted);
  }
  @media (max-width: 47.99rem) {
    .card {
      grid-template-columns: repeat(8, minmax(0, 1fr));
    }
  }
  /* The reader's own colours are few, so a dashed line tells one more mark
     from the others. */
  @media (forced-colors: active) {
    .marks > span {
      --course-solid: CanvasText;
      forced-color-adjust: none;
      color: Canvas;
    }
    .marks > :is(.excused, .sick) {
      background: GrayText;
    }
    .marks > .upcoming {
      background: none;
      outline: 1px dashed GrayText;
      outline-offset: -1px;
    }
  }
</style>
