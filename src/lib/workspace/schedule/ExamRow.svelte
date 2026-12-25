<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import BoardRow from "../today/BoardRow.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { examKind } from "./exam-text";
  import { examOver, type ExamItem } from "./exams";
  import { examTopic } from "./schedule";

  /**
   * An exam or special session on its day's board: when, which course, where
   * and what kind. It opens what it belongs to, or its page in the browser.
   */
  let { exam }: { exam: ExamItem } = $props();
  const ws = getWorkspace();

  const topic = $derived(examTopic(exam));
  /** Its page, when the app has nothing more to say about it. */
  const page = $derived(exam.event ? undefined : exam.url);
  /** Today's stay listed after they end, as finished classes do. */
  const over = $derived(examOver(exam, ws.now));
</script>

{#snippet sub()}<span class="row-sub topic">{topic}</span>{/snippet}
{#snippet kind()}
  <span class="kind"
    >{examKind(exam.kind)}{#if page}<span class="leaves"
        ><Icon name="arrow-square-out" size={20} /></span
      >{/if}</span
  >
{/snippet}

<BoardRow
  start={exam.time}
  end={exam.endTime}
  course={exam.courseIdentity ?? exam.course}
  title={exam.course}
  room={exam.location}
  standing={over ? "done" : undefined}
  sub={topic ? sub : undefined}
  state={kind}
  href={page}
  onclick={exam.event
    ? () => exam.event && ws.openEvent(exam.event)
    : page
      ? (event) => ws.openExternal(event, page)
      : undefined}
/>

<style>
  .topic {
    overflow-wrap: anywhere;
    text-wrap: balance;
  }
  /* The arrow of a row that leaves the app comes right after its kind. */
  .kind {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* With room, where any row has one, the kinds still end on one line. */
  @container rows (min-width: 42rem) {
    .kind {
      gap: var(--space-3);
    }
    :global(.rows:has(.leaves)) .kind:not(:has(.leaves)) {
      padding-inline-end: calc(1.25rem + var(--space-3));
    }
  }
  .leaves {
    display: grid;
    color: var(--fg-faint);
  }
</style>
