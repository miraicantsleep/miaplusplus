<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import ToggleChip from "$lib/components/ui/ToggleChip.svelte";
  import { mondayOf, type AgendaEvent } from "$lib/workspace/data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { isTyping } from "$lib/workspace/keys";
  import AgendaList from "$lib/workspace/schedule/AgendaList.svelte";
  import ExamStrip from "$lib/workspace/schedule/ExamStrip.svelte";
  import MonthGrid from "$lib/workspace/schedule/MonthGrid.svelte";
  import {
    intervalName,
    periodLabel,
    step,
    viewOptions,
    visibleDays,
  } from "$lib/workspace/schedule/schedule";
  import Timeline from "$lib/workspace/schedule/Timeline.svelte";
  import WeekGrid from "$lib/workspace/schedule/WeekGrid.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import {
    getWorkspace,
    type ScheduleView,
  } from "$lib/workspace/workspace.svelte";

  const ws = getWorkspace();
  const prefs = ws.schedule;
  const selected = $derived(prefs.date ?? ws.today);
  const days = $derived(visibleDays(prefs.view, selected));
  // Earlier weeks come from Presensi; later weeks stop at the semester's end.
  $effect(() => ws.ensureAttendance());
  $effect(() => ws.ensureTeachingWeek());
  const byDay = $derived.by(() => {
    const map = new Map<string, AgendaEvent[]>();
    for (const event of ws.calendarEvents) {
      if (event.kind === "class" ? !prefs.classes : !prefs.deadlines) continue;
      const list = map.get(event.date) ?? [];
      list.push(event);
      map.set(event.date, list);
    }
    return map;
  });
  const visibleCount = $derived(
    days.reduce((total, day) => total + (byDay.get(day)?.length ?? 0), 0),
  );
  const currentWeek = $derived(mondayOf(ws.today));
  /** Earlier weeks wait for Presensi's meetings. */
  const pastPending = $derived(
    !ws.demo &&
      prefs.classes &&
      days[0] < currentWeek &&
      !ws.attendance.data &&
      ws.attendance.loading,
  );
  /** The first and last class of the semester, as far as MIA tells. */
  const classSpan = $derived.by(() => {
    const dates = ws.calendarEvents
      .filter((event) => event.kind === "class")
      .map((event) => event.date);
    return dates.length
      ? { first: dates[0], last: dates[dates.length - 1] }
      : null;
  });
  const outsideSemester = $derived(
    !ws.demo &&
      !pastPending &&
      prefs.classes &&
      !!classSpan &&
      (days[days.length - 1] < classSpan.first || days[0] > classSpan.last),
  );
  const outsideDeadlineRange = $derived(
    !!ws.firstDate &&
      !!ws.lastDate &&
      prefs.deadlines &&
      (days[days.length - 1] < ws.firstDate || days[0] > ws.lastDate),
  );
  const loading = $derived(
    !ws.events.length &&
      (ws.classesLoading ||
        ws.deadlinesLoading ||
        (prefs.deadlines && ws.classroomDetailsLoading)),
  );

  /**
   * Which way the last move went (-1 back, 1 forward, 0 a view change). The
   * calendar slides in that direction; a step keeps the blocks still instead
   * of growing them again.
   */
  let travel = $state(0);
  let stepped = $state(false);
  const viewKey = $derived(`${prefs.view}|${days[0]}`);

  function go(direction: number) {
    travel = direction;
    stepped = true;
    prefs.date = step(prefs.view, selected, direction);
  }
  /** Asks the agenda to bring today into view, as a calendar's Today does. */
  let todayJump = $state(0);
  function goToday() {
    todayJump++;
    if (!prefs.date || prefs.date === ws.today) return;
    travel = selected > ws.today ? -1 : 1;
    stepped = true;
    prefs.date = undefined;
  }
  function openDay(day: string) {
    travel = 0;
    stepped = false;
    prefs.date = day;
    prefs.view = "day";
  }
  function setView(view: ScheduleView) {
    travel = 0;
    stepped = false;
    prefs.view = view;
  }

  function onkeydown(event: KeyboardEvent) {
    if (
      event.defaultPrevented ||
      event.ctrlKey ||
      event.metaKey ||
      event.altKey ||
      ws.keyLeader ||
      ws.commandOpen ||
      ws.sheetOpen ||
      ws.shortcutsOpen ||
      ws.logoutOpen ||
      ws.checkInOpen ||
      isTyping(event)
    )
      return;
    const key = event.key.toLowerCase();
    const inScroller =
      event.target instanceof Element && !!event.target.closest(".scroller");
    const view = viewOptions.find(
      (option) => option.keys.toLowerCase() === key,
    );
    if (view) setView(view.value);
    else if (key === "t") goToday();
    else if (key === "j" || (event.key === "ArrowLeft" && !inScroller)) go(-1);
    else if (key === "k" || (event.key === "ArrowRight" && !inScroller)) go(1);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<PageHeader title={t("Schedule")} stickyToolbar>
  {#snippet context()}
    <span aria-live="polite"
      >{periodLabel(prefs.view, selected, locale.tag)}</span
    >
  {/snippet}
  {#snippet actions()}
    {#if ws.demo}<Badge icon="info">{t("Sample data")}</Badge>{/if}
  {/snippet}
  {#snippet toolbar()}
    <div class="nav" role="group" aria-label={t("Period")}>
      <IconButton
        class="nav-step"
        icon="caret-left"
        label={t("Previous {value1}", { value1: t(intervalName(prefs.view)) })}
        keys={["J"]}
        onclick={() => go(-1)}
      />
      <Button
        size="sm"
        variant="secondary"
        disabled={prefs.view !== "agenda" &&
          (!prefs.date || prefs.date === ws.today)}
        onclick={goToday}>{t("Today")}</Button
      >
      <IconButton
        class="nav-step"
        icon="caret-right"
        label={t("Next {value1}", { value1: t(intervalName(prefs.view)) })}
        keys={["K"]}
        onclick={() => go(1)}
      />
    </div>
    <div class="filters" role="group" aria-label={t("Show")}>
      <ToggleChip bind:pressed={prefs.classes}>{t("Classes")}</ToggleChip>
      <ToggleChip bind:pressed={prefs.deadlines}>{t("Deadlines")}</ToggleChip>
    </div>
    <div class="views">
      <Segmented
        bind:value={prefs.view}
        onchange={() => {
          travel = 0;
          stepped = false;
        }}
        options={viewOptions.map((option) => ({
          ...option,
          label: t(option.label),
        }))}
        label={t("Calendar view")}
        size="sm"
      />
    </div>
  {/snippet}
</PageHeader>

<div class="content">
  <SyncNotices services={["classroom", "mia"]} />
  {#if pastPending}
    <Notice tone="neutral" live
      >{t("Loading earlier classes from Presensi.")}</Notice
    >
  {:else if outsideSemester && classSpan}
    <Notice tone="neutral" icon="calendar-blank" live>
      {t("Classes this semester run from")}
      {formatDay(classSpan.first, {
        day: "numeric",
        month: "short",
      })}
      {t("to")}
      {formatDay(classSpan.last, { day: "numeric", month: "short" })}.
      {#snippet action()}
        <Button size="sm" variant="ghost" onclick={goToday}
          >{t("This week")}</Button
        >
      {/snippet}
    </Notice>
  {/if}
  {#if outsideDeadlineRange}
    <Notice tone="neutral" icon="calendar-blank" live>
      {t("Classroom deadlines are loaded from")}
      {formatDay(ws.firstDate!, {
        day: "numeric",
        month: "short",
      })}
      {t("to")}
      {formatDay(ws.lastDate!, { day: "numeric", month: "short" })}.
    </Notice>
  {/if}

  {#if loading}
    <div class="loading" role="status" aria-label={t("Loading schedule")}>
      {#each [0, 1, 2, 3, 4] as row (row)}
        <div class="loading-row">
          <span class="skeleton" style="width: 3rem; height: 1.75rem"></span>
          <span
            class="skeleton"
            style="width: {30 +
              ((row * 17) % 40)}%; height: 1.75rem; margin-left: {(row * 13) %
              30}%"
          ></span>
        </div>
      {/each}
    </div>
  {:else if !prefs.classes && !prefs.deadlines}
    <EmptyState icon="calendar-blank" title={t("All filters off")}>
      {t("Enable Classes or Deadlines to view the schedule.")}
      {#snippet action()}
        <Button
          size="sm"
          onclick={() => {
            prefs.classes = true;
            prefs.deadlines = true;
          }}>{t("Show everything")}</Button
        >
      {/snippet}
    </EmptyState>
  {:else}
    {#key viewKey}
      <div class="view" class:stepped style:--dir={travel}>
        {#if prefs.view === "timeline"}
          {#if visibleCount}
            <Timeline
              {days}
              {byDay}
              today={ws.today}
              now={ws.now}
              onselect={(event) => ws.openEvent(event)}
              onday={openDay}
            />
          {:else}
            {@render nothing()}
          {/if}
        {:else if prefs.view === "week" || prefs.view === "day"}
          <!-- Said above the grid, where it is seen before the empty hours. -->
          {#if !visibleCount}<p class="quiet">
              {t("Nothing scheduled")}
              {prefs.view === "day" ? t("on this day") : t("this week")}.
            </p>{/if}
          <WeekGrid
            {days}
            {byDay}
            today={ws.today}
            now={ws.now}
            onselect={(event) => ws.openEvent(event)}
            onday={openDay}
          />
        {:else if prefs.view === "month"}
          {#if !visibleCount}<p class="quiet">
              {t("Nothing scheduled this month.")}
            </p>{/if}
          <MonthGrid
            {days}
            month={selected.slice(0, 7)}
            {byDay}
            today={ws.today}
            onselect={(event) => ws.openEvent(event)}
            onday={openDay}
          />
        {:else}
          <AgendaList
            jump={todayJump}
            {days}
            {byDay}
            today={ws.today}
            now={ws.now}
            onselect={(event) => ws.openEvent(event)}
          />
        {/if}
      </div>
    {/key}
  {/if}
  {#if ws.exams.length}
    <div class="exam-section">
      <ExamStrip
        exams={ws.exams}
        today={ws.today}
        heading="Exams & special sessions"
      />
    </div>
  {/if}
</div>

{#snippet nothing()}
  <div class="frame">
    <EmptyState icon="calendar-blank" title={t("Nothing scheduled this week")}>
      {#if !(ws.classesReady && ws.deadlinesReady)}
        {t("Some services have not loaded, so this week may be incomplete.")}
      {/if}
      {#snippet action()}
        <Button size="sm" variant="secondary" onclick={goToday}
          >{t("Go to this week")}</Button
        >
      {/snippet}
    </EmptyState>
  </div>
{/snippet}

<style>
  .nav,
  .filters {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .nav :global(.nav-step) {
    width: 1.75rem;
    height: 1.75rem;
  }
  /* A finger needs the full target the other icon buttons get. */
  @media (pointer: coarse) {
    .nav :global(.nav-step) {
      width: var(--target-touch);
      height: var(--target-touch);
    }
  }
  .filters {
    gap: var(--space-1-5);
    margin-inline-start: var(--space-1);
    padding-inline-start: var(--space-3);
    border-inline-start: 1px solid var(--line);
  }
  .views {
    margin-inline-start: auto;
  }
  .exam-section {
    margin-top: var(--space-2);
  }
  /* On a phone the exams open a new section under the agenda, a
     --section-break below the last row's text, less what that row and the
     page's own gap already give. */
  @media (max-width: 40rem) {
    .exam-section {
      margin-top: calc(
        var(--section-break) - var(--list-row-space) - var(--space-4)
      );
    }
  }
  /* Moving between periods slides the calendar the way you went. */
  .view {
    display: grid;
    gap: var(--space-3);
    animation: slide-in 300ms var(--ease-out) both;
  }
  .view.stepped :global(:is(.grow-x, .grow-y, .drop-in)) {
    animation: none;
  }
  .content {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-4) var(--page-gutter) 0;
  }
  .loading,
  .frame {
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .loading {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-5);
  }
  .loading-row {
    display: flex;
    gap: var(--space-4);
  }
  .quiet {
    margin: 0 0 var(--space-3);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    text-align: center;
  }
  @media (max-width: 47.99rem) {
    .views {
      order: -1;
      width: 100%;
      margin: 0;
      overflow-x: auto;
      overscroll-behavior: contain;
    }
    /* The views share the full row, so it ends on the page's edge with
       the filters under it. */
    .views :global(.segmented) {
      display: flex;
    }
    .views :global(.segmented button) {
      flex: 1 1 auto;
    }
    .filters {
      margin-inline-start: auto;
      padding-inline-start: 0;
      border: 0;
    }
  }
</style>
