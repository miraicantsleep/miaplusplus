<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import { addDays, type AgendaEvent } from "$lib/workspace/data";
  import {
    dayLoad,
    formatDay,
    longDate,
  } from "$lib/workspace/display-format.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import AttendanceWatch from "$lib/workspace/today/AttendanceWatch.svelte";
  import Deadlines from "$lib/workspace/today/Deadlines.svelte";
  import Departures from "$lib/workspace/today/Departures.svelte";
  import Lead from "$lib/workspace/today/Lead.svelte";
  import { greeting } from "$lib/workspace/today/greeting";
  import News from "$lib/workspace/today/News.svelte";
  import { overview } from "$lib/workspace/today/overview";
  import UpcomingExams from "$lib/workspace/today/UpcomingExams.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * Today: the one thing to know first over the day drawn to scale, then the
   * day as a board and the day after; beside them, what is due, which courses
   * run out of absences and what lecturers posted.
   */
  const ws = getWorkspace();
  $effect(() => ws.ensureTeachingWeek());

  const view = $derived(overview(ws.calendarEvents, ws.today, ws.now));
  /** Until MIA answers, the lead waits: a deadline is never "next" while an
   *  earlier class may still be on its way. */
  const loading = $derived(ws.classesLoading && view.lead?.state !== "now");
  const isToday = $derived(view.day === ws.today);
  const tomorrow = $derived(addDays(ws.today, 1));
  const after = $derived(
    ws.calendarEvents.filter((event) => event.date === tomorrow),
  );
  /** An empty day already led to the next one; what is on tomorrow is only
   *  said when that is another day, and that it is free once all is in. */
  const showTomorrow = $derived(
    ws.classesReady &&
      !loading &&
      (after.length
        ? isToday || view.day !== tomorrow
        : isToday && ws.calendarReady),
  );
  const hello = $derived(
    ws.demo ? "" : greeting(ws.auth.status.name, ws.now, locale.language),
  );
  const open = (event: AgendaEvent) => ws.openEvent(event);
  const shortDay = {
    weekday: "long",
    day: "numeric",
    month: "short",
  } as const;
</script>

<!-- Without a date Schedule follows today, also when that is another day. -->
{#snippet toSchedule(day: string)}
  <a
    class="more"
    href="/schedule"
    onclick={() =>
      ws.showSchedule({ date: day === ws.today ? undefined : day })}
    >{t("Open Schedule")}<Icon name="arrow-right" size={16} class="nudge" /></a
  >
{/snippet}

{#snippet board(day: string, items: AgendaEvent[], headed: boolean)}
  <Departures
    flat
    {headed}
    events={items}
    now={ws.now}
    next={view.lead?.state === "next" ? view.lead.event : undefined}
    label={headed
      ? t("Today's classes and deadlines")
      : t("Classes and deadlines on {value1}", {
          value1: formatDay(day, longDate),
        })}
    onselect={open}
  />
{/snippet}

<PageHeader title={t("Today")}>
  {#snippet context()}
    <time datetime={ws.today}>{formatDay(ws.today, longDate)}</time>
    {#if ws.teachingWeek != null}
      <span
        >{ws.teachingWeek > 0
          ? t("Lecture week {value1}", { value1: ws.teachingWeek })
          : t("Outside the lecture period")}</span
      >
    {/if}
    {#if hello}<span>{hello}</span>{/if}
  {/snippet}
</PageHeader>

<div class="page-body">
  <SyncNotices services={["classroom", "mia", "attendance", "week"]} />

  <div class="split">
    <div>
      <div>
        <Lead lead={view.lead} {loading} />

        {#if loading}
          <section class="section" aria-labelledby="board-title">
            <header class="section-head">
              <h2 id="board-title">{t("Today's schedule")}</h2>
            </header>
            <RowSkeletons flat label={t("Loading schedule")} />
          </section>
        {:else if view.items.length}
          <section class="section" aria-labelledby="board-title">
            <header class="section-head">
              <h2 id="board-title">
                {#if isToday}
                  {t("Today's schedule")}
                {:else}
                  {t("Next class day")}
                  <span class="n">{formatDay(view.day, shortDay)}</span>
                {/if}
              </h2>
              <span class="end num">{dayLoad(view.items)}</span>
            </header>
            {@render board(view.day, view.items, isToday)}
            {#if !showTomorrow}{@render toSchedule(view.day)}{/if}
          </section>
        {/if}

        {#if showTomorrow}
          <section class="section" aria-labelledby="tomorrow-title">
            <header class="section-head">
              <h2 id="tomorrow-title">
                {t("Tomorrow")}
                <span class="n">{formatDay(tomorrow, shortDay)}</span>
              </h2>
              <span class="end num">{dayLoad(after)}</span>
            </header>
            {#if after.length}
              {@render board(tomorrow, after, false)}
            {:else}
              <p class="quiet">{t("Nothing scheduled tomorrow.")}</p>
            {/if}
            {@render toSchedule(tomorrow)}
          </section>
        {/if}

        <UpcomingExams />
      </div>

      <aside aria-label={t("Deadlines, announcements and attendance")}>
        <Deadlines />
        <AttendanceWatch />
        <News />
      </aside>
    </div>
  </div>
</div>

<style>
  /* The day beside its deadlines: wider than this they drift apart. */
  .page-body {
    --page-end: max(var(--page-gutter), calc(100% - 96rem));
  }
  .section > .more {
    justify-self: start;
  }
  .quiet {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* What stands beside the day is quieter: smaller tags, no lines between
     its rows and one between its groups. */
  aside {
    --keyline: 3.375rem;
    --row-line: transparent;
    --section-gap: var(--space-6);
  }
  aside > :global(.section + .section) {
    padding-top: var(--section-gap);
    border-top: 1px solid var(--line);
  }
  /* In the window the app opens with there is room for both columns once the
     rows of the day fold. */
  @container split (min-width: 58rem) and (max-width: 63.99rem) {
    .split > div {
      grid-template-columns: minmax(0, 1fr) 19rem;
    }
  }
  @container split (max-width: 57.99rem) {
    aside {
      padding-top: var(--section-gap);
      border-top: 1px solid var(--line);
    }
  }
  @media (max-width: 47.99rem) {
    aside {
      --section-gap: var(--space-8);
    }
  }
</style>
