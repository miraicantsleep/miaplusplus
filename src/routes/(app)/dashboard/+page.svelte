<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { lineStyle } from "$lib/components/course/courses.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { stillOpen } from "$lib/workspace/assignments/status";
  import { addDays, eventTimestamp } from "$lib/workspace/data";
  import {
    classLoad,
    courseOf,
    duration,
    endTimestamp,
    formatDay,
    formatMinutes,
    longDate,
    relativeTime,
    timeLeft,
  } from "$lib/workspace/display-format.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import DayRibbon from "$lib/workspace/today/DayRibbon.svelte";
  import Departures from "$lib/workspace/today/Departures.svelte";
  import DueSoon from "$lib/workspace/today/DueSoon.svelte";
  import AttendanceWatch from "$lib/workspace/today/AttendanceWatch.svelte";
  import Announcements from "$lib/workspace/today/Announcements.svelte";
  import ExamStrip from "$lib/workspace/schedule/ExamStrip.svelte";
  import {
    checkedIn,
    liveTitle,
    openForCheckIn,
  } from "$lib/workspace/presensi/checkin";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  const ws = getWorkspace();
  $effect(() => ws.ensureTeachingWeek());

  // Links from the previous single-page layout keep working.
  const legacy: Record<string, string> = {
    "#presensi": "/presensi",
    "#agenda": "/schedule",
    "#week": "/schedule",
    "#assignments": "/assignments",
    "#due": "/assignments",
    "#skem": "/record",
    "#record": "/record",
  };
  $effect(() => {
    const target = legacy[page.url.hash];
    if (target) void goto(target, { replaceState: true });
  });

  const todayItems = $derived(
    ws.events.filter((event) => event.date === ws.today),
  );
  /** Today ends at tomorrow; planning the rest of the week is Schedule's job. */
  const tomorrow = $derived(addDays(ws.today, 1));
  // Semester-wide, so Sunday's tomorrow is next week's Monday.
  const tomorrowItems = $derived(
    ws.calendarEvents.filter((event) => event.date === tomorrow),
  );
  const tomorrowLoad = $derived(classLoad(tomorrowItems));
  function planWeek() {
    ws.schedule.date = ws.today;
    ws.schedule.view = "timeline";
    void goto("/schedule");
  }
  /** The next class or deadline still to act on; submitted work is done. */
  const nextToday = $derived(
    todayItems.find(
      (event) =>
        eventTimestamp(event) > ws.now &&
        (event.kind !== "deadline" || stillOpen(event)),
    ),
  );
  const todayLoad = $derived(classLoad(todayItems));
  const classCount = $derived(todayLoad.count);
  /** Today's deadlines with something still to do; submitted ones are done. */
  const dueCount = $derived(
    todayItems.filter((event) => event.kind === "deadline" && stillOpen(event))
      .length,
  );
  const doneCount = $derived(todayLoad.deadlines - dueCount);
  /** "3 classes (6 h 40 min)": how many, and how long in class. */
  function classesLabel(load: { count: number; minutes: number }) {
    const count = `${load.count} ${t(load.count === 1 ? "class" : "classes")}`;
    return load.minutes ? `${count} (${formatMinutes(load.minutes)})` : count;
  }
  const todaySummary = $derived(
    `${classesLabel(todayLoad)} · ${
      !dueCount && doneCount
        ? t("{doneCount} submitted", { doneCount })
        : `${dueCount} ${t(dueCount === 1 ? "deadline" : "deadlines")}`
    }`,
  );
  const tomorrowSummary = $derived(
    [
      tomorrowLoad.count ? classesLabel(tomorrowLoad) : "",
      tomorrowLoad.deadlines
        ? `${tomorrowLoad.deadlines} ${t(tomorrowLoad.deadlines === 1 ? "deadline" : "deadlines")}`
        : "",
    ]
      .filter(Boolean)
      .join(" · "),
  );
  /** The one thing to know first: what is on, or the next class or deadline. */
  const lead = $derived.by(() => {
    const current = ws.currentClass;
    if (current?.date === ws.today)
      return {
        event: current,
        status: t("On now"),
        countdown: timeLeft(endTimestamp(current), ws.now),
      };
    if (nextToday)
      return {
        event: nextToday,
        status:
          nextToday.kind === "class" ? t("Next class") : t("Next deadline"),
        countdown:
          (nextToday.kind === "deadline" ? t("Due ") : "") +
          relativeTime(eventTimestamp(nextToday), ws.now),
      };
    const next = ws.nextClass;
    if (next)
      return {
        event: next,
        status: t("{value1}. Next class {value2}", {
          value1: classCount
            ? t("No more classes today")
            : t("No classes today"),
          value2:
            next.date === tomorrow
              ? t("Tomorrow").toLocaleLowerCase()
              : formatDay(next.date, nextDayFormat),
        }),
        countdown: relativeTime(eventTimestamp(next), ws.now),
        later: true,
      };
    return { event: undefined, status: "", countdown: "" };
  });
  const nextDayFormat = {
    weekday: "long",
    day: "numeric",
    month: "short",
  } as const;
  /** Until MIA answers, the lead waits: a deadline is never "next" while an
   *  earlier class may still be on its way. */
  const loadingLead = $derived(ws.classesLoading && !ws.currentClass);
  const loadingSchedule = $derived(
    ws.classesLoading && (ws.deadlinesLoading || !todayItems.length),
  );
  /** MIA failed, so "nothing today" can't be known. */
  const classesFailed = $derived(!ws.classesReady && !ws.classesLoading);
  /** A day with nothing on: the board shows the next class day instead. */
  const nextDay = $derived(
    !todayItems.length && ws.nextClass ? ws.nextClass.date : undefined,
  );
  const nextDayItems = $derived(
    nextDay ? ws.calendarEvents.filter((event) => event.date === nextDay) : [],
  );
  const nextDaySummary = $derived.by(() => {
    const load = classLoad(nextDayItems);
    return [
      load.count ? classesLabel(load) : "",
      load.deadlines
        ? `${load.deadlines} ${t(load.deadlines === 1 ? "deadline" : "deadlines")}`
        : "",
    ]
      .filter(Boolean)
      .join(" · ");
  });
  /** Tomorrow repeats nothing: hidden when it is the next class day shown
   *  above, or when an empty day already led to the next one. */
  const showTomorrow = $derived(
    !(nextDay && (nextDay === tomorrow || !tomorrowItems.length)),
  );
  const lectureWeek = $derived(
    ws.teachingWeek == null
      ? ""
      : ws.teachingWeek > 0
        ? t("Lecture week {value1}", { value1: ws.teachingWeek })
        : t("Outside the lecture period"),
  );
  const pastCount = $derived(
    ws.pastDeadlines.filter((event) => event.date >= addDays(ws.today, -14))
      .length,
  );
  /** Float attendance above announcements when any course is at or over the limit. */
  const urgentAttendance = $derived(
    ws.attendanceRisks.some(
      (item) => item.risk.state === "over" || item.risk.state === "risk",
    ),
  );
  const greeting = $derived.by(() => {
    const hour = Number(
      new Intl.DateTimeFormat("en-GB", {
        timeZone: "Asia/Jakarta",
        hour: "2-digit",
        hourCycle: "h23",
      }).format(new Date(ws.now)),
    );
    const first = ws.demo ? "" : ws.auth.status.name?.trim().split(/\s+/)[0];
    // Indonesian splits the day four ways (pagi, siang, sore, malam);
    // English three. Both say evening from 18:00 until 04:00.
    const night = hour < 4 || hour >= 18;
    const part = t(
      night
        ? "evening"
        : locale.language === "id"
          ? hour < 11
            ? "morning"
            : hour < 15
              ? "afternoon"
              : "late afternoon"
          : hour < 12
            ? "morning"
            : "afternoon",
    );
    return first ? t("Good {part}, {first}", { part, first }) : "";
  });
</script>

<PageHeader title={t("Today")}>
  {#snippet context()}
    <time datetime={ws.today}>{formatDay(ws.today, longDate)}</time>
    {#if lectureWeek}<span class="sep" aria-hidden="true">·</span><span
        >{lectureWeek}</span
      >{/if}
    {#if greeting}<span class="sep" aria-hidden="true">·</span><span
        >{greeting}</span
      >{/if}
  {/snippet}
  {#snippet actions()}
    {#if ws.demo}
      <Badge icon="info">{t("Sample data")}</Badge>
    {:else}
      <Button
        size="sm"
        variant="ghost"
        icon="arrows-clockwise"
        loading={ws.refreshing}
        disabled={!ws.canRefresh}
        onclick={() => ws.refresh()}>{t("Refresh")}</Button
      >
    {/if}
  {/snippet}
</PageHeader>

<div class="today-frame">
  <div class="today">
    <div class="primary">
      <SyncNotices services={["classroom", "mia", "attendance"]} />

      <section
        class={["day-panel", lead.event && "course-tone"]}
        style={lead.event ? lineStyle(courseOf(lead.event)) : undefined}
        aria-labelledby="lead-title"
      >
        {#if loadingLead}
          <div class="lead" aria-hidden="true">
            <span class="skeleton" style="width: 55%; height: 1.5rem"></span>
            <span class="skeleton" style="width: 35%; height: 0.875rem"></span>
          </div>
          <h2 id="lead-title" class="sr-only">
            {t("Loading today's schedule")}
          </h2>
        {:else if lead.event && lead.status}
          <!-- A button can't hold a heading, so the heading is read first and
               the button repeats it visually. -->
          <h2 id="lead-title" class="sr-only">
            {lead.status}: {lead.event.title}
          </h2>
          <button
            type="button"
            class="lead"
            onclick={() => lead.event && ws.openEvent(lead.event)}
          >
            <span class="lead-main">
              <span class="lead-title-row">
                <CourseTag name={courseOf(lead.event)} />
                <span class="lead-title">{lead.event.title}</span>
              </span>
              <span class="lead-meta facts num">
                <span class="status" class:later={lead.later}
                  >{lead.status}</span
                >
                {#if lead.event.kind === "deadline"}
                  <span
                    >{t("Due {value1} WIB", { value1: lead.event.time })}</span
                  >
                  <span class="lead-course">{lead.event.course}</span>
                {:else}
                  <span
                    >{lead.event.endTime
                      ? `${lead.event.time}–${lead.event.endTime}`
                      : lead.event.time} WIB</span
                  >
                  {#if lead.event.location}<span
                      ><span class="plate">{lead.event.location}</span></span
                    >{/if}
                  {#if lead.event.endTime}<span class="lead-duration"
                      >{duration(lead.event.time, lead.event.endTime)}</span
                    >{/if}
                {/if}
              </span>
            </span>
            <span class="countdown num">{lead.countdown}</span>
          </button>
        {:else}
          <div class="lead quiet">
            <span class="lead-main">
              <h2 id="lead-title">
                {classesFailed
                  ? t("Your timetable is unavailable")
                  : t("No classes left this semester")}
              </h2>
              {#if classesFailed}
                <span class="lead-meta">
                  {t("MIA did not load. Use the notice above to try again.")}
                </span>
              {/if}
            </span>
          </div>
        {/if}
        {#if ws.live && openForCheckIn(ws.live)}
          <div class="check-in">
            <Icon name="user-check" size={18} />
            <p>
              <strong>{t("Check-in open")}</strong>
              <span>{liveTitle(ws.live, locale.language, true)}</span>
            </p>
            <Button
              size="sm"
              variant="primary"
              onclick={() => (ws.checkInOpen = true)}>{t("Check in")}</Button
            >
          </div>
        {:else if ws.live && checkedIn(ws.live)}
          <p class="checked-in">
            <Icon name="check-circle" weight="fill" size={16} />
            {t("Checked in to {course}", {
              course: liveTitle(ws.live, locale.language, true),
            })}
          </p>
        {/if}
        {#if todayItems.length}
          <DayRibbon
            events={todayItems}
            now={ws.now}
            onselect={(event) => ws.openEvent(event)}
          />
        {/if}
      </section>

      {#snippet planLink()}
        <button type="button" class="plan-week" onclick={planWeek}>
          {t("Open Schedule")}
          <Icon name="arrow-right" size={12} class="nudge" />
        </button>
      {/snippet}

      <section class="block" aria-labelledby="board-title">
        <header class="block-head">
          {#if nextDay && !loadingSchedule}
            <h2 id="board-title">
              {t("Next class day")}
              <span class="count">{formatDay(nextDay, nextDayFormat)}</span>
            </h2>
            <span class="count num">{nextDaySummary}</span>
          {:else}
            <h2 id="board-title">{t("Today's schedule")}</h2>
            {#if todayItems.length}
              <span class="count num">{todaySummary}</span>
            {/if}
          {/if}
        </header>
        {#if loadingSchedule}
          <div
            class="skeleton-rows"
            role="status"
            aria-label={t("Loading schedule")}
          >
            {#each [62, 48, 70] as width (width)}
              <div class="skeleton-row">
                <span class="skeleton" style="width: 2.75rem; height: 1rem"
                ></span>
                <span class="skeleton" style="width: {width}%; height: 1rem"
                ></span>
              </div>
            {/each}
          </div>
        {:else if todayItems.length}
          <Departures
            flush
            events={todayItems}
            now={ws.now}
            next={nextToday}
            label={t("Today's classes and deadlines")}
            onselect={(event) => ws.openEvent(event)}
          />
          {#if ws.classesLoading}
            <p class="quiet-line">{t("Loading today's classes from MIA…")}</p>
          {/if}
        {:else if nextDay}
          <Departures
            dense
            flush
            events={nextDayItems}
            now={ws.now}
            label={t("Classes and deadlines on {value1}", {
              value1: formatDay(nextDay, longDate),
            })}
            onselect={(event) => ws.openEvent(event)}
          />
        {:else}
          <EmptyState
            icon="calendar-check"
            level={3}
            title={ws.classesReady && ws.deadlinesReady
              ? t("Nothing scheduled today")
              : t("Today may be incomplete")}
          >
            {#if !(ws.classesReady && ws.deadlinesReady)}
              {t(
                "Some services did not load, so classes or deadlines may be missing.",
              )}
            {/if}
          </EmptyState>
        {/if}
        {#if !showTomorrow}{@render planLink()}{/if}
      </section>

      {#if showTomorrow}
        <section class="block" aria-labelledby="tomorrow-title">
          <header class="block-head">
            <h2 id="tomorrow-title">
              {t("Tomorrow")}
              <span class="count"
                >{formatDay(tomorrow, {
                  weekday: "long",
                  day: "numeric",
                  month: "short",
                })}</span
              >
            </h2>
            {#if tomorrowItems.length}
              <span class="count num">{tomorrowSummary}</span>
            {/if}
          </header>
          {#if tomorrowItems.length}
            <Departures
              dense
              flush
              events={tomorrowItems}
              now={ws.now}
              label={t("Classes and deadlines on {value1}", {
                value1: formatDay(tomorrow, longDate),
              })}
              onselect={(event) => ws.openEvent(event)}
            />
          {:else if !ws.classesLoading}
            <p class="quiet-line">{t("Nothing scheduled tomorrow.")}</p>
          {/if}
          {@render planLink()}
        </section>
      {/if}

      {#if ws.soonExams.length}
        <section class="block">
          <ExamStrip
            exams={ws.soonExams}
            today={ws.today}
            heading="Upcoming exams"
            compact
          />
        </section>
      {/if}
    </div>

    <aside
      class="rail"
      aria-label={t("Deadlines, announcements and attendance")}
    >
      <section class="block" aria-labelledby="due-title">
        <header class="block-head">
          <h2 id="due-title">{t("Due this week")}</h2>
          <a class="more" href="/assignments"
            >{t("All")} <Icon name="arrow-right" size={12} class="nudge" /></a
          >
        </header>
        {#if ws.deadlinesLoading && !ws.deadlines.length}
          <div
            class="skeleton-rows"
            role="status"
            aria-label={t("Loading deadlines")}
          >
            {#each [80, 64, 72] as width (width)}
              <span class="skeleton" style="width: {width}%; height: 0.875rem"
              ></span>
            {/each}
          </div>
        {:else if !ws.deadlinesReady}
          <p class="quiet-line">{t("Classroom deadlines are unavailable.")}</p>
        {:else}
          <DueSoon
            upcoming={ws.upcomingDeadlines}
            today={ws.today}
            now={ws.now}
            onselect={(event) => ws.openEvent(event)}
          />
          {#if !ws.upcomingDeadlines.some((event) => event.date < addDays(ws.today, 7))}
            <p class="quiet-line">
              {#if ws.classroomDetailsLoading}
                {t("Checking Classroom for more deadlines…")}
              {:else}
                <Icon name="check-circle" size={14} />
                {t("Nothing due this week.")}
              {/if}
            </p>
          {/if}
          {#if pastCount}
            <a class="past-link" href="/assignments?filter=past">
              {t("{count} recently passed", { count: pastCount })}
              <Icon name="arrow-right" size={12} class="nudge" />
            </a>
          {/if}
          {#if ws.datelessDeadlines.length}
            {@const n = ws.datelessDeadlines.length}
            <a class="past-link" href="/assignments">
              {t("{count} without a due date", { count: n })}
              <Icon name="arrow-right" size={12} class="nudge" />
            </a>
          {/if}
        {/if}
      </section>

      {#if urgentAttendance}
        <AttendanceWatch />
        <Announcements />
      {:else}
        <Announcements />
        <AttendanceWatch />
      {/if}
    </aside>
  </div>
</div>

<style>
  /*
    The page follows the width it actually has (sidebar open or collapsed):
    one column, then the day (board, then tomorrow) beside the rail. Today
    ends at tomorrow; the week belongs to Schedule.
  */
  .today-frame {
    container-type: inline-size;
  }
  .today {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas: "primary" "rail";
    align-items: start;
    gap: var(--space-6) var(--space-8);
    max-width: 96rem;
    padding: var(--space-4) var(--page-gutter) 0;
  }
  .primary {
    grid-area: primary;
  }
  .primary,
  .rail {
    display: grid;
    gap: var(--space-6);
    min-width: 0;
  }
  .rail {
    grid-area: rail;
    gap: var(--space-5);
  }
  .rail > :global(.block + .block) {
    padding-top: var(--space-5);
    border-top: 1px solid var(--line);
  }
  .block-head .count {
    margin-inline-start: var(--space-1-5);
    font-weight: 400;
  }
  .plan-week {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    gap: var(--space-1);
    min-height: 1.5rem;
    margin-inline-start: calc(var(--row-inset) * -1);
    padding: var(--space-1) var(--row-inset);
    border: 0;
    border-radius: var(--radius-xs);
    background: none;
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    cursor: pointer;
    transition:
      color var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out);
  }
  .plan-week:hover {
    color: var(--fg);
    background: var(--hover);
  }
  @container (max-width: 61.99rem) {
    .today .rail {
      padding-top: var(--space-5);
      border-top: 1px solid var(--line);
    }
  }
  @container (min-width: 40rem) and (max-width: 61.99rem) {
    .today .rail {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: var(--space-8);
    }
    .today .rail > :global(.block + .block) {
      padding-top: 0;
      border-top: 0;
    }
    .today .rail > :global(:last-child) {
      grid-column: 1 / -1;
      padding-top: var(--space-5);
      border-top: 1px solid var(--line);
    }
  }
  @container (min-width: 62rem) {
    .today {
      grid-template-columns: minmax(0, 1fr) 19rem;
      grid-template-areas: "primary rail";
    }
    .rail {
      position: sticky;
      top: calc(var(--header-height) + var(--space-5));
    }
  }
  .sep {
    color: var(--fg-faint);
  }
  .day-panel {
    display: grid;
    gap: var(--space-4);
    padding: var(--panel-pad);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .lead {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    margin: calc(var(--space-2) * -1);
    width: calc(100% + var(--space-4));
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  div.lead {
    display: grid;
    gap: var(--space-2);
  }
  button.lead:hover {
    background: var(--hover);
  }
  .lead-main {
    display: grid;
    gap: var(--space-1-5);
    min-width: 0;
  }
  /* The tag sits centered on the title's first line when a long name wraps. */
  .lead-title-row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2-5, 0.625rem);
    min-width: 0;
  }
  .lead-title-row :global(.tag) {
    margin-top: 0.3125rem;
  }
  .lead h2,
  .lead-title {
    display: block;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.01em;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quiet h2 {
    white-space: normal;
  }
  .lead-meta {
    row-gap: 0.125rem;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  /* A narrow hero gives the course its own line, and leaves out the
     length the time range already shows, so the facts keep to one line. */
  @container (max-width: 34rem) {
    .lead-course {
      flex-basis: 100%;
    }
    .lead-duration {
      display: none;
    }
  }
  .status {
    color: var(--accent-ink);
    font-weight: 500;
  }
  /* Blue is for now and next today; a later day reads in plain ink. */
  .status.later {
    color: var(--fg);
  }
  .plate {
    display: inline-flex;
    align-items: center;
    height: 1.25rem;
    padding: 0 0.375rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    color: var(--fg);
    font: 500 var(--text-xs) / 1 var(--font-mono);
  }
  /* Presensi is waiting for this class's code: the one action that
     cannot wait, set on the accent tint so it reads before the ribbon. */
  .check-in {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--accent-soft);
    color: var(--accent-ink);
    animation: rise-in 320ms var(--ease-out) both;
  }
  .check-in p {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 0 var(--space-1-5);
    min-width: 0;
    margin: 0;
    font-size: var(--text-sm);
  }
  .check-in strong {
    font-weight: 600;
  }
  .check-in span {
    color: var(--fg);
  }
  .checked-in {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .checked-in :global(svg) {
    color: var(--success);
  }
  .countdown {
    flex: none;
    color: var(--fg);
    font-size: var(--text-xl);
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  /* Global within Today so rail sections in their own components match. */
  .today :global(.block) {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
  }
  .today :global(.block-head) {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .today :global(.block-head h2) {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .count {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .today :global(.more),
  .past-link {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    transition: color var(--dur-1) var(--ease-out);
  }
  .today :global(.more:hover),
  .past-link:hover {
    color: var(--fg);
  }
  /* Links stay at least 24px tall to tap. */
  .today :global(.more),
  .past-link {
    min-height: 1.5rem;
  }
  .past-link {
    padding: var(--space-1) 0;
  }
  .quiet-line {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    margin: 0;
    padding: var(--space-2) 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .skeleton-rows {
    display: grid;
    gap: var(--space-3);
    padding: var(--row-inset);
  }
  .skeleton-row {
    display: flex;
    gap: var(--space-4);
  }
  @media (max-width: 47.99rem) {
    .lead {
      flex-direction: column;
      align-items: flex-start;
      gap: var(--space-2);
    }
    .lead h2,
    .lead-title {
      white-space: normal;
    }
    .countdown {
      order: -1;
      font-size: var(--text-lg);
    }
    /* A 36px target to tap, laid out at 24px so the links keep close to
       what they belong to. */
    .plan-week,
    .today :global(.more),
    .past-link {
      min-height: 2.25rem;
      margin-block: -0.375rem;
    }
  }
  /* A phone reads Today as one long column on the list rhythm (see
     --section-break): a section opens a --section-break below the text
     before it, its heading sits a --list-break above its content, and
     where a hairline parts two sections it halves the break. A section's
     last row and first row already pad their text by --list-row-space. */
  @container (max-width: 39.99rem) {
    .today {
      row-gap: calc(var(--list-break) - var(--list-row-space));
    }
    .primary {
      gap: calc(var(--section-break) - var(--list-row-space));
    }
    .rail {
      gap: calc(var(--list-break) - var(--list-row-space));
    }
    .today .rail,
    .rail > :global(.block + .block) {
      padding-top: var(--list-break);
    }
    .today :global(.block) {
      gap: calc(var(--list-break) - var(--list-row-space));
    }
    /* The heading row is trimmed to its letters, and its link's taller
       target overhangs it rather than pushing the content down. */
    .today :global(.block-head) {
      line-height: 1;
    }
    .today :global(.block-head h2),
    .today :global(.block-head > .count) {
      text-box: trim-both cap alphabetic;
    }
    .today :global(.block-head h2) {
      font-size: var(--text-base);
    }
    .today :global(.block-head .more) {
      margin-block: -0.75rem;
    }
    /* The one card on the page gets a little more air around its parts. */
    .day-panel {
      gap: var(--space-5);
      padding: var(--space-5);
    }
  }
</style>
