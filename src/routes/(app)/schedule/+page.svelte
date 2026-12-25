<script lang="ts">
  import { untrack } from "svelte";
  import { DropdownMenu } from "bits-ui";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import ToggleChip from "$lib/components/ui/ToggleChip.svelte";
  import { mondayOf, type AgendaEvent } from "$lib/workspace/data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import { pageShortcut } from "$lib/workspace/keys";
  import AgendaList from "$lib/workspace/schedule/AgendaList.svelte";
  import ExamList from "$lib/workspace/schedule/ExamList.svelte";
  import MonthGrid from "$lib/workspace/schedule/MonthGrid.svelte";
  import {
    intervalName,
    periodLabel,
    step,
    stuckHeight,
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

  /** Classes and deadlines in one calendar, the only page as wide as the
   *  window. */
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
  const empty = $derived(!days.some((day) => byDay.has(day)));
  /** Everything for these days is in, so one without anything is free. */
  const complete = $derived(ws.calendarReady && !pastPending);
  const loading = $derived(
    (empty && pastPending) ||
      (!ws.events.length &&
        (ws.classesLoading ||
          ws.deadlinesLoading ||
          (prefs.deadlines && ws.classroomDetailsLoading))),
  );

  /** How many exams the page lists under the calendar; their own page has
   *  every one. */
  const shownExams = 5;

  /** The two filters: chips where there is room, else in a menu. */
  const filters = [
    ["classes", "Classes"],
    ["deadlines", "Deadlines"],
  ] as const;
  const shown = $derived(
    prefs.classes === prefs.deadlines
      ? t(prefs.classes ? "All" : "Nothing")
      : t(prefs.classes ? "Classes" : "Deadlines"),
  );
  const filtered = $derived(!prefs.classes || !prefs.deadlines);
  const viewName = $derived(
    viewOptions.find((option) => option.value === prefs.view)!.label,
  );

  /**
   * Which way the last move went (-1 back, 1 forward, 0 a view change). The
   * calendar slides in that direction; a step keeps the blocks still instead
   * of growing them again.
   */
  let travel = $state(0);
  let stepped = $state(false);
  const viewKey = $derived(`${prefs.view}|${days[0]}`);
  /** A view drawn on hours takes a phone's whole width. */
  const hourly = $derived(prefs.view !== "month" && prefs.view !== "agenda");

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
    if (!pageShortcut(event, ws)) return;
    const key = event.key.toLowerCase();
    const view = viewOptions.find(
      (option) => option.keys.toLowerCase() === key,
    );
    if (view) setView(view.value);
    else if (key === "t") goToday();
    else if (key === "j" || event.key === "ArrowLeft") go(-1);
    else if (key === "k" || event.key === "ArrowRight") go(1);
    else return;
    event.preventDefault();
  }

  let body = $state<HTMLElement>();
  /** Another view opens at the top of the page, under its dates. Another week
   *  of the agenda opens at the top of the list, so the arrows stay under the
   *  finger. A step in any other view keeps the place among the hours. */
  const opening = $derived(prefs.view === "agenda" ? viewKey : prefs.view);
  $effect(() => {
    void opening;
    if (!body) return;
    const top = untrack(() => stepped)
      ? body.getBoundingClientRect().top + scrollY - stuckHeight()
      : 0;
    if (scrollY > top) scrollTo({ top, behavior: "instant" });
  });

  /** The hours, the weekdays and the agenda's days stop under the toolbar,
   *  which large text may break into two lines. */
  let stuck = $state(0);
  $effect(() => {
    const observer = new ResizeObserver(() => (stuck = stuckHeight()));
    for (const bar of document.querySelectorAll(".topbar, .page-toolbar"))
      observer.observe(bar);
    return () => observer.disconnect();
  });
</script>

<svelte:window {onkeydown} />

{#snippet tick(checked: boolean)}
  {#if checked}<Icon name="check" size={18} weight="bold" class="trail" />{/if}
{/snippet}

<!-- The filters, and on a phone the views as well. -->
{#snippet menu(withViews: boolean)}
  <DropdownMenu.Root>
    <DropdownMenu.Trigger>
      {#snippet child({ props })}
        <Button
          {...props}
          icon={withViews && filtered ? "funnel-simple" : undefined}
          iconRight="caret-down"
        >
          {#if withViews}
            <span class="sr-only">{t("Calendar view")}:</span>
            {t(viewName)}
          {/if}
          <span class={{ "sr-only": withViews }}
            ><span class="sr-only">{t("Show")}:</span> {shown}</span
          >
        </Button>
      {/snippet}
    </DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <DropdownMenu.Content
        class="ui-menu"
        align="end"
        sideOffset={6}
        style="min-width: 12rem"
      >
        {#if withViews}
          <DropdownMenu.RadioGroup
            value={prefs.view}
            onValueChange={(view) => setView(view as ScheduleView)}
          >
            <DropdownMenu.GroupHeading class="ui-menu-label"
              >{t("Calendar view")}</DropdownMenu.GroupHeading
            >
            {#each viewOptions as { value, label } (value)}
              <DropdownMenu.RadioItem class="ui-menu-item" {value}>
                {#snippet children({ checked })}
                  {t(label)}
                  {@render tick(checked)}
                {/snippet}
              </DropdownMenu.RadioItem>
            {/each}
          </DropdownMenu.RadioGroup>
          <DropdownMenu.Separator class="ui-menu-separator" />
        {/if}
        <DropdownMenu.Group>
          <DropdownMenu.GroupHeading class="ui-menu-label"
            >{t("Show")}</DropdownMenu.GroupHeading
          >
          {#each filters as [kind, label] (kind)}
            <DropdownMenu.CheckboxItem
              class="ui-menu-item"
              closeOnSelect={false}
              bind:checked={prefs[kind]}
            >
              {#snippet children({ checked })}
                {t(label)}
                {@render tick(checked)}
              {/snippet}
            </DropdownMenu.CheckboxItem>
          {/each}
        </DropdownMenu.Group>
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>
{/snippet}

<div class="schedule" style:--stuck="{stuck}px">
  <PageHeader title={t("Schedule")}>
    {#snippet context()}
      <span class="num" aria-live="polite"
        >{periodLabel(prefs.view, selected, locale.tag)}</span
      >
    {/snippet}
    {#snippet actions()}
      {#if ws.exams.length}
        <Button href="/schedule/exams" icon="clock-countdown"
          >{t("Exams")}<span class="count num">{ws.exams.length}</span></Button
        >
      {/if}
    {/snippet}
    {#snippet toolbar()}
      <div class="nav" role="group" aria-label={t("Period")}>
        <IconButton
          icon="caret-left"
          label={t("Previous {value1}", {
            value1: t(intervalName(prefs.view)),
          })}
          keys={["J"]}
          onclick={() => go(-1)}
        />
        <Button
          variant="ghost"
          disabled={prefs.view !== "agenda" &&
            (!prefs.date || prefs.date === ws.today)}
          onclick={goToday}>{t("Today")}</Button
        >
        <IconButton
          icon="caret-right"
          label={t("Next {value1}", { value1: t(intervalName(prefs.view)) })}
          keys={["K"]}
          onclick={() => go(1)}
        />
      </div>
      <div class="filters" role="group" aria-label={t("Show")}>
        {#each filters as [kind, label] (kind)}
          <ToggleChip bind:pressed={prefs[kind]}>{t(label)}</ToggleChip>
        {/each}
      </div>
      <div class="filter-menu">{@render menu(false)}</div>
      <div class="view-menu">{@render menu(true)}</div>
      <div class="views">
        <Segmented
          bind:value={prefs.view}
          onchange={setView}
          options={viewOptions.map((option) => ({
            ...option,
            label: t(option.label),
          }))}
          label={t("Calendar view")}
        />
      </div>
    {/snippet}
  </PageHeader>

  <div class="page-body" bind:this={body}>
    <div class="notices">
      <SyncNotices services={["classroom", "mia", "week"]} />
      {#if pastPending}
        <Notice tone="neutral" live
          >{t("Loading earlier classes from Presensi.")}</Notice
        >
      {:else if outsideSemester && classSpan}
        <Notice tone="neutral" icon="calendar-blank" live>
          {t("Classes this semester run from")}
          {formatDay(classSpan.first, { day: "numeric", month: "short" })}
          {t("to")}
          {formatDay(classSpan.last, { day: "numeric", month: "short" })}.
          {#snippet action()}
            <Button size="sm" onclick={goToday}>{t("This week")}</Button>
          {/snippet}
        </Notice>
      {/if}
      {#if outsideDeadlineRange}
        <Notice tone="neutral" icon="calendar-blank" live>
          {t("Classroom deadlines are loaded from")}
          {formatDay(ws.firstDate!, { day: "numeric", month: "short" })}
          {t("to")}
          {formatDay(ws.lastDate!, { day: "numeric", month: "short" })}.
        </Notice>
      {/if}
    </div>

    {#if loading}
      {#if prefs.view === "agenda"}
        <RowSkeletons label={t("Loading schedule")} count={6} />
      {:else}
        <div
          class="panel wait"
          class:hourly
          role="status"
          aria-label={t("Loading schedule")}
        >
          {#each days.slice(0, 7) as day, index (day)}
            <div class="wait-row">
              <span class="skeleton date"></span>
              <span
                class="skeleton block"
                style="width: {18 +
                  ((index * 5) % 12)}%; margin-inline-start: {4 +
                  ((index * 23) % 45)}%"
              ></span>
            </div>
          {/each}
        </div>
      {/if}
    {:else if !prefs.classes && !prefs.deadlines}
      <EmptyState icon="calendar-blank" title={t("All filters off")}>
        {t("Enable Classes or Deadlines to view the schedule.")}
        {#snippet action()}
          <Button
            onclick={() => {
              prefs.classes = true;
              prefs.deadlines = true;
            }}>{t("Show everything")}</Button
          >
        {/snippet}
      </EmptyState>
    {:else}
      {#key viewKey}
        <div class="view" class:stepped class:hourly style:--dir={travel}>
          {#if prefs.view === "timeline"}
            {#if !empty}
              <Timeline
                {days}
                {byDay}
                today={ws.today}
                now={ws.now}
                onselect={(event) => ws.openEvent(event)}
                onday={openDay}
              />
            {:else}
              <EmptyState icon="calendar-blank" title={t("Nothing scheduled")}>
                {#if !complete}
                  {t(
                    "Some services have not loaded, so this week may be incomplete.",
                  )}
                {/if}
                {#snippet action()}
                  {#if days[0] !== currentWeek && !outsideSemester}
                    <Button onclick={goToday}>{t("Go to this week")}</Button>
                  {/if}
                {/snippet}
              </EmptyState>
            {/if}
          {:else if prefs.view === "week" || prefs.view === "day"}
            <WeekGrid
              {days}
              {byDay}
              {complete}
              today={ws.today}
              now={ws.now}
              onselect={(event) => ws.openEvent(event)}
              onday={openDay}
            />
          {:else if prefs.view === "month"}
            <MonthGrid
              {days}
              month={selected.slice(0, 7)}
              {byDay}
              {complete}
              today={ws.today}
              onselect={(event) => ws.openEvent(event)}
              onday={openDay}
            />
          {:else}
            <AgendaList
              jump={todayJump}
              {days}
              {byDay}
              {complete}
              today={ws.today}
              now={ws.now}
              onselect={(event) => ws.openEvent(event)}
            />
          {/if}
        </div>
      {/key}
    {/if}

    {#if ws.exams.length}
      <section class="section" aria-labelledby="exams-title">
        <header class="section-head">
          <h2 id="exams-title">
            {t("Upcoming exams")}<span class="n num">{ws.exams.length}</span>
          </h2>
          {#if ws.exams.length > shownExams}
            <a class="more" href="/schedule/exams"
              >{t("All")}<Icon name="arrow-right" size={16} class="nudge" /></a
            >
          {/if}
        </header>
        <ExamList exams={ws.exams.slice(0, shownExams)} nested />
      </section>
    {/if}
  </div>
</div>

<style>
  .schedule {
    --page-edge: var(--page-gutter);
    container: schedule / inline-size;
    /* A period sliding in from the side makes nothing to scroll to. Not
       `overflow-x`: Safari 16 paints nothing in a box clipped one way. */
    overflow: clip;
  }
  .count {
    margin-inline-start: var(--space-2);
    color: var(--fg-muted);
    font-weight: 400;
  }

  /* Back, today and forward are one control. */
  .nav {
    --corner: calc(var(--radius-sm) - 1px);
    display: flex;
    height: var(--control-md);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
  }
  .nav > :global(button) {
    height: 100%;
    border-radius: 0;
  }
  .nav > :global(button:first-child) {
    border-radius: var(--corner) 0 0 var(--corner);
  }
  .nav > :global(button:last-child) {
    border-radius: 0 var(--corner) var(--corner) 0;
  }
  .nav > :global(button + button) {
    border-inline-start: 1px solid var(--line-strong);
  }
  .nav > :global(button:focus-visible) {
    outline-offset: -3px;
  }
  .filters {
    display: flex;
    gap: var(--space-2);
  }
  .filter-menu,
  .view-menu {
    display: none;
  }
  .views,
  .view-menu {
    margin-inline-start: auto;
  }
  @container schedule (max-width: 54rem) {
    .filters {
      display: none;
    }
    .filter-menu {
      display: block;
    }
  }
  /* One line on a phone too: the views join the filters in one menu. */
  @container schedule (max-width: 46.5rem) {
    .filter-menu,
    .views {
      display: none;
    }
    .view-menu {
      display: block;
    }
  }
  @media (max-width: 47.99rem) {
    /* The exams stay beside the name instead of taking a line of their own. */
    .schedule :global(.page-header .name) {
      flex-basis: 8rem;
    }
    .hourly {
      margin-inline: calc(var(--page-edge) * -1);
    }
    .hourly:global(.panel),
    .hourly > :global(.panel) {
      border-inline-width: 0;
      border-radius: 0;
    }
  }

  .notices {
    display: grid;
    gap: var(--space-2);
  }
  .notices:not(:has(*)) {
    display: none;
  }
  .wait {
    display: grid;
    gap: var(--space-5);
  }
  .wait-row {
    display: flex;
    align-items: center;
  }
  .wait .date {
    width: 2.5rem;
    height: 2.5rem;
  }
  .wait .block {
    height: 4rem;
    border-radius: var(--radius-sm);
  }

  /* Moving between periods slides the calendar the way you went. */
  .view {
    animation: slide-in 300ms var(--ease-out) both;
  }
  .view.stepped :global(:is(.grow-x, .grow-y, .drop-in)) {
    animation: none;
  }
  /* The hours, the dates or the day stay under the toolbar, so what gets
     focus stops below them. */
  .view :global(button) {
    scroll-margin-top: var(--space-16);
  }
</style>
