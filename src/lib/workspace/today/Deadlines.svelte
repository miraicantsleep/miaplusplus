<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import { dueSoon, stillOpen } from "../assignments/status";
  import { addDays, eventTimestamp } from "../data";
  import {
    courseOf,
    dayLabel,
    isAhead,
    relativeTime,
  } from "../display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";

  /** What is due within seven days with something still to do, and the way to
   *  what this list leaves out. */
  const ws = getWorkspace();

  const soon = $derived(
    ws.upcomingDeadlines
      .filter(
        (event) => isAhead(event, ws.now) && event.date < addDays(ws.today, 7),
      )
      .slice(0, 6),
  );
  const passed = $derived(
    ws.pastDeadlines.filter(
      (event) => event.date >= addDays(ws.today, -14) && stillOpen(event),
    ).length,
  );
  const dateless = $derived(ws.datelessDeadlines.length);
</script>

<section class="section" aria-labelledby="due-title">
  <header class="section-head">
    <h2 id="due-title">{t("Due this week")}</h2>
    <a class="more" href="/assignments"
      >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
    >
  </header>
  {#if ws.deadlinesLoading}
    <RowSkeletons flat label={t("Loading deadlines")} />
  {:else}
    {#if soon.length}
      <ul class="rows flat">
        {#each soon as event, index (event.id)}
          {@const left = relativeTime(eventTimestamp(event), ws.now)}
          <li class="enter" style:--i={index}>
            <button
              type="button"
              class="row"
              onclick={() => ws.openEvent(event)}
            >
              <span class="row-lead"
                ><CourseTag name={courseOf(event)} size="sm" /></span
              >
              <span class="row-main">
                <span class="row-title">{event.title}</span>
                <span class="row-sub when num">
                  <span class:soon={dueSoon(event, ws.now)}
                    >{event.undated
                      ? t("End of week (no date)")
                      : `${dayLabel(event.date, ws.today)}, ${event.time}`}</span
                  >
                  <span
                    >{event.submission === "draft"
                      ? t("Draft · due {value1}", { value1: left })
                      : t("Due {value1}", { value1: left })}</span
                  >
                </span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="quiet">
        {#if !ws.deadlinesReady}
          {t("Classroom deadlines are unavailable.")}
        {:else if ws.classroomDetailsLoading}
          {t("Checking Classroom for more deadlines…")}
        {:else}
          <Icon name="check-circle" size={20} />
          {t("Nothing due this week.")}
        {/if}
      </p>
    {/if}
    {#if ws.deadlinesReady && (passed || dateless)}
      <p class="rest num">
        {#if passed}
          <a class="more" href="/assignments?filter=past"
            >{t("{count} recently passed", { count: passed })}<Icon
              name="arrow-right"
              size={16}
              class="nudge"
            /></a
          >
        {/if}
        {#if dateless}
          <a class="more" href="/assignments"
            >{t("{count} without a due date", { count: dateless })}<Icon
              name="arrow-right"
              size={16}
              class="nudge"
            /></a
          >
        {/if}
      </p>
    {/if}
  {/if}
</section>

<style>
  /* When it is due, and at the end of the line how long that is. */
  .when {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 var(--space-3);
    font-size: var(--text-xs);
  }
  .soon {
    color: var(--accent-ink);
    font-weight: 500;
  }
  .quiet {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .rest {
    display: grid;
    justify-items: start;
    margin: 0;
  }
  .rest .more {
    min-height: 2.25rem;
  }
</style>
