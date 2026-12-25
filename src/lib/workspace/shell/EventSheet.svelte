<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { goto } from "$app/navigation";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { courseKey } from "$lib/components/course/key";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon, { type IconName } from "$lib/components/ui/Icon.svelte";
  import Sheet from "$lib/components/ui/Sheet.svelte";
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import {
    activityLabels,
    dueSoon,
    isFinished,
    kindOf,
    submissionBadge,
  } from "../assignments/status";
  import { classroomCourseFor } from "../classroom/match";
  import {
    eventTimestamp,
    itsApps,
    mondayOf,
    type AgendaEvent,
    type ClassroomCourse,
  } from "../data";
  import {
    courseOf,
    dayLabel,
    duration,
    endTimestamp,
    formatDay,
    longDate,
    relativeTime,
    timeRange,
  } from "../display-format.svelte";
  import { courseHref } from "../materials/courses";
  import { checkedIn, openForCheckIn } from "../presensi/checkin";
  import { getWorkspace } from "../workspace.svelte";

  /**
   * One class or deadline in full: where it stands, its facts, what to do
   * about it, and what else its course has coming.
   */
  const ws = getWorkspace();
  const event = $derived(ws.selected ? ws.eventName(ws.selected) : null);
  const source = $derived(event?.kind === "class" ? itsApps[1] : itsApps[2]);
  const url = $derived(event?.url || source.url);

  /** A class is named by its title, so the line over it says what it is. */
  const lead = $derived.by(() => {
    if (!event) return "";
    if (event.kind === "deadline") return event.course || t("Deadline");
    return [t("Class"), event.course !== event.title && event.course]
      .filter(Boolean)
      .join(" · ");
  });
  /** Where it stands in words, blue while it is on or due within a day. */
  const status = $derived.by(() => {
    if (!event) return null;
    if (event.dateless) return { text: t("No due date") };
    const start = eventTimestamp(event);
    if (event.kind === "deadline")
      return {
        now: dueSoon(event, ws.now),
        text: t(start < ws.now ? "Passed {value1}" : "Due {value1}", {
          value1: relativeTime(start, ws.now),
        }),
      };
    const end = endTimestamp(event);
    if (end < ws.now) return { text: t("Finished") };
    if (start <= ws.now)
      return {
        now: true,
        text: t("In progress, ends {value1}", {
          value1: relativeTime(end, ws.now),
        }),
      };
    return {
      text: t("Starts {value1}", { value1: relativeTime(start, ws.now) }),
    };
  });
  const submission = $derived(
    event?.kind === "deadline"
      ? submissionBadge(
          event.submission,
          !event.dateless && eventTimestamp(event) < ws.now,
          event.activity,
        )
      : null,
  );

  /** MIA can list someone twice for one class. */
  const lecturers = $derived([...new Set(event?.lecturers)]);

  /** Presensi has this class running now. */
  const live = $derived(
    !!event &&
      !!ws.liveEvent &&
      ws.liveEvent.date === event.date &&
      ws.liveEvent.time === event.time &&
      ws.liveEvent.title === event.title,
  );
  const canCheckIn = $derived(live && openForCheckIn(ws.live));

  /** Classroom's course page for a class, or its course list when the class
   *  has no clear match there (or the list has not loaded). */
  const classroomCourses = "https://classroom.its.ac.id/my/courses.php";
  $effect(() => {
    if (ws.sheetOpen && event?.kind === "class") {
      ws.ensureClassroomCourses();
      ws.ensureMaterials();
    }
  });
  /** Until Classroom's course list is there, the materials name the courses. */
  const enrolled = $derived<ClassroomCourse[]>(
    ws.classroomCourses.data ??
      (ws.courseMaterials?.courses ?? []).map(({ id, name, url }) => ({
        id,
        name,
        url,
        shortName: null,
        idNumber: null,
      })),
  );
  const classCourse = $derived(
    event?.kind === "class"
      ? (classroomCourseFor(
          { ...event, title: event.sourceCourse ?? event.title },
          enrolled,
        ) ?? classroomCourseFor(event, enrolled))
      : undefined,
  );
  const classUrl = $derived(classCourse?.url || classroomCourses);
  /** The class's Classroom course, when its lecturers have posted materials. */
  const materialCourse = $derived(
    ws.courseMaterials?.courses.find(
      (course) => course.id === classCourse?.id && course.sections.length,
    ),
  );

  const deadlineCourse = $derived(
    event?.kind === "deadline" ? courseKey(courseOf(event)) : "",
  );
  const alsoDue = $derived(
    event?.kind === "deadline"
      ? ws.upcomingDeadlines.filter(
          (other) =>
            other.id !== event.id &&
            courseKey(courseOf(other)) === deadlineCourse,
        )
      : [],
  );
  const classesThisWeek = $derived(
    event?.kind === "deadline"
      ? ws.classes.filter(
          (item) =>
            courseKey(courseOf(item)) === deadlineCourse &&
            mondayOf(item.date) === mondayOf(ws.today),
        )
      : [],
  );

  /** The sheet closes first. On Android that is a step back in the history,
   *  which would undo a page that is already on its way. */
  let next = "";
  function leaveFor(path: string) {
    next = path;
    ws.sheetOpen = false;
  }
  function onclosed() {
    ws.selected = null;
    if (next) void goto(next);
    next = "";
  }
  /** A phone has room for the day itself, a wider screen for its week. */
  const phone = new MediaQuery("(max-width: 47.99rem)");
  function showInSchedule() {
    if (!event) return;
    const week = event.kind === "class" ? "week" : "timeline";
    ws.showSchedule({ date: event.date, view: phone.current ? "day" : week });
    leaveFor("/schedule");
  }
  function startCheckIn() {
    ws.sheetOpen = false;
    ws.checkInOpen = true;
  }
  /** Puts another item in this sheet and starts it from the top. */
  async function openNext(
    other: AgendaEvent,
    click: MouseEvent & { currentTarget: HTMLElement },
  ) {
    const sheet = click.currentTarget.closest<HTMLElement>(".ui-sheet");
    ws.openEvent(other);
    await tick();
    sheet?.focus();
    sheet?.querySelector(".sheet-body")?.scrollTo({ top: 0 });
  }
</script>

{#snippet fact(icon: IconName, label: string, body: Snippet, tone?: string)}
  <div class="row">
    <dt class={["row-lead", tone]}>
      <Icon name={icon} size={24} /><span class="sr-only">{label}</span>
    </dt>
    <dd class="row-main">{@render body()}</dd>
  </div>
{/snippet}

{#snippet more(
  id: string,
  title: string,
  icon: IconName,
  items: AgendaEvent[],
  name: (item: AgendaEvent) => string,
  detail: Snippet<[AgendaEvent]>,
)}
  <section class="others" aria-labelledby={id}>
    <h3 class="band" {id}>{title}</h3>
    <ul>
      {#each items as item (item.id)}
        <li>
          <button
            type="button"
            class="row"
            onclick={(click) => openNext(item, click)}
          >
            <span class="row-lead"><Icon name={icon} size={24} /></span>
            <span class="row-main">
              <span class="row-title">{name(item)}</span>
              <span class="row-sub facts num">{@render detail(item)}</span>
            </span>
            <Icon name="caret-right" size={20} class="chev" />
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

{#snippet dueDetail(item: AgendaEvent)}
  <span>{dayLabel(item.date, ws.today)}, {item.time}</span>
{/snippet}
{#snippet classDetail(item: AgendaEvent)}
  <span>{timeRange(item)}</span>
  {#if item.location}
    <span><span class="plate small">{item.location}</span></span>
  {/if}
{/snippet}

<Sheet bind:open={ws.sheetOpen} title={event?.title ?? t("Details")} {onclosed}>
  {#snippet header()}
    {#if event}
      <span class="lead"><CourseTag name={courseOf(event)} />{lead}</span>
    {/if}
  {/snippet}

  {#if event}
    {#if status}
      <p class="status num" class:now={status.now}>{status.text}</p>
    {/if}

    <dl>
      {#if !event.dateless}
        {#snippet when()}
          <span>{formatDay(event.date, longDate)}</span>
          <span class="row-sub num">
            {#if event.undated}
              {event.time} WIB · {t("End of week (no date)")}
            {:else}
              {event.time}{event.endTime ? `–${event.endTime}` : ""} WIB{event.endTime
                ? ` · ${duration(event.time, event.endTime)}`
                : ""}
            {/if}
          </span>
        {/snippet}
        {@render fact(
          "clock",
          event.kind === "class" ? t("When") : t("Deadline"),
          when,
        )}
      {/if}
      {#if event.location}
        {#snippet room()}<span class="plate">{event.location}</span>{/snippet}
        {@render fact("map-pin", t("Room"), room)}
      {/if}
      {#if event.kind === "deadline" && (submission || kindOf(event) === "assign")}
        {#snippet handedIn()}
          {#if submission}
            <span class={submission.tone}>{t(submission.label)}</span>
          {:else}
            <span class="neutral"
              >{ws.checkingSubmissions
                ? t("Checking Classroom…")
                : t("Classroom shows no status")}</span
            >
          {/if}
        {/snippet}
        {@render fact(
          isFinished(event) ? "check-circle" : "circle",
          t("Submission"),
          handedIn,
          submission?.tone,
        )}
      {/if}
      {#if event.kind === "deadline" && kindOf(event) !== "assign"}
        {#snippet type()}{t(activityLabels[kindOf(event)])}{/snippet}
        {@render fact("clipboard-text", t("Type"), type)}
      {/if}
      {#if live && checkedIn(ws.live)}
        {#snippet present()}
          <span class="success">{t("Checked in")}</span>
        {/snippet}
        {@render fact("user-check", t("Presensi"), present, "success")}
      {/if}
      {#if lecturers.length}
        {#snippet names()}
          {#each lecturers as name (name)}<span>{name}</span>{/each}
        {/snippet}
        {@render fact(
          "chalkboard-teacher",
          lecturers.length === 1 ? t("Lecturer") : t("Lecturers"),
          names,
        )}
      {/if}
    </dl>

    {#if event.description}
      <p class="description">{serviceMessage(event.description)}</p>
    {/if}

    <div class="actions">
      {#if event.kind === "class"}
        {#if canCheckIn}
          <Button
            size="lg"
            variant="primary"
            icon="user-check"
            onclick={startCheckIn}>{t("Check in")}</Button
          >
        {/if}
        <Button
          size={canCheckIn ? "md" : "lg"}
          variant={canCheckIn ? "secondary" : "primary"}
          href={classUrl}
          target="_blank"
          rel="noopener noreferrer"
          iconRight="arrow-square-out"
          title={classCourse?.url
            ? t("Open {value1} in Classroom", { value1: classCourse.name })
            : t("Open your courses in Classroom")}
          onclick={(click: MouseEvent) => ws.openExternal(click, classUrl)}
          >{t("Open in Classroom")}</Button
        >
        <Button
          href={url}
          target="_blank"
          rel="noopener noreferrer"
          iconRight="arrow-square-out"
          onclick={(click: MouseEvent) => ws.openExternal(click, url)}
          >{t("Open MIA")}</Button
        >
        {#if materialCourse}
          <Button
            icon="books"
            onclick={() => leaveFor(courseHref(materialCourse))}
            >{t("Materials")}</Button
          >
        {/if}
      {:else}
        <Button
          size="lg"
          variant="primary"
          href={url}
          target="_blank"
          rel="noopener noreferrer"
          iconRight="arrow-square-out"
          onclick={(click: MouseEvent) => ws.openExternal(click, url)}
          >{event.url
            ? t("Open in Classroom")
            : t("Open {value1}", { value1: source.name })}</Button
        >
      {/if}
      <!-- Work without a date has no day to show. -->
      {#if !event.dateless}
        <Button icon="calendar-dots" onclick={showInSchedule}
          >{t("Show in schedule")}</Button
        >
      {/if}
    </div>

    {#if alsoDue.length}
      {@render more(
        "sheet-also-due",
        t("Also due for this course"),
        "flag",
        alsoDue,
        (item) => item.title,
        dueDetail,
      )}
    {/if}
    {#if classesThisWeek.length}
      {@render more(
        "sheet-classes",
        t("Class this week"),
        "calendar-blank",
        classesThisWeek,
        (item) => formatDay(item.date, { weekday: "long" }),
        classDetail,
      )}
    {/if}
  {/if}
</Sheet>

<style>
  /* The tag and the course stand on the lines of the rows below. */
  .lead {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
    line-height: 1.35;
    overflow-wrap: anywhere;
  }
  .status {
    margin: 0 0 var(--space-5);
    color: var(--fg-muted);
    font-size: var(--text-md);
    font-weight: 500;
    text-wrap: balance;
  }
  .status.now {
    color: var(--accent-ink);
  }
  /* The sheet is the frame, so its lists run to its edges. */
  dl,
  .others {
    margin: 0 calc(var(--inset) * -1);
  }
  dl > .row,
  .others {
    border-top: 1px solid var(--line);
  }
  /* Most facts are one line, and the icon stays level with all of it. */
  dl > .row {
    --row-text: 1.75rem;
    align-items: center;
  }
  dl {
    border-bottom: 1px solid var(--line);
  }
  dd {
    justify-items: start;
    margin: 0;
    line-height: 1.4;
    overflow-wrap: anywhere;
  }
  .neutral {
    color: var(--fg-muted);
  }
  .success {
    color: var(--success);
  }
  .warning {
    color: var(--warning);
  }
  .danger {
    color: var(--danger);
  }
  .description {
    margin: var(--space-5) 0 0;
    line-height: 1.6;
  }
  /* The main action takes the whole width, the others only their own. */
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-top: var(--space-5);
  }
  .actions > :global(.lg) {
    flex-basis: 100%;
  }
  .actions + .others {
    margin-top: var(--space-6);
  }
  .others ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .others li {
    border-top: 1px solid var(--line);
  }
</style>
