<script lang="ts">
  import { serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { goto } from "$app/navigation";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { courseKey } from "$lib/components/course/courses.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Sheet from "$lib/components/ui/Sheet.svelte";
  import { eventTimestamp, itsApps, mondayOf } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import {
    courseOf,
    dayLabel,
    duration,
    endTimestamp,
    longDate,
    relativeTime,
  } from "$lib/workspace/display-format.svelte";
  import {
    activityLabels,
    stillOpen,
    submissionBadge,
  } from "../assignments/status";
  import { classroomCourseFor } from "../classroom/match";
  import { openForCheckIn } from "../presensi/checkin";
  import { getWorkspace } from "../workspace.svelte";

  /** Peek at one class or deadline, with its source link. */
  const ws = getWorkspace();
  const event = $derived(ws.selected ? ws.eventName(ws.selected) : null);
  const source = $derived(event?.kind === "class" ? itsApps[1] : itsApps[2]);
  const url = $derived(event?.url || source.url);

  /** Classroom's course page for a class, or its course list when the class
   *  has no clear match there (or the list has not loaded). */
  const classroomCourses = "https://classroom.its.ac.id/my/courses.php";
  $effect(() => {
    if (ws.sheetOpen && event?.kind === "class") {
      ws.ensureClassroomCourses();
      ws.ensureMaterials();
    }
  });
  const classCourse = $derived(
    event?.kind === "class" && !ws.demo && ws.classroomCourses.data
      ? (classroomCourseFor(
          { ...event, title: event.sourceCourse ?? event.title },
          ws.classroomCourses.data,
        ) ?? classroomCourseFor(event, ws.classroomCourses.data))
      : undefined,
  );
  const classUrl = $derived(classCourse?.url ?? classroomCourses);
  /** The class's Classroom course, when its lecturers have posted materials. */
  const materialCourse = $derived(
    classCourse &&
      ws.materials.data?.courses.some(
        (course) => course.id === classCourse.id && course.sections.length,
      )
      ? classCourse
      : undefined,
  );
  function openMaterials() {
    if (!materialCourse) return;
    ws.sheetOpen = false;
    void goto(`/materials?course=${materialCourse.id}`);
  }
  const status = $derived.by(() => {
    if (!event) return null;
    if (event.kind === "deadline" && event.dateless)
      return { tone: "neutral", text: t("No due date") };
    const start = eventTimestamp(event);
    if (event.kind === "deadline")
      return start < ws.now
        ? {
            tone: "neutral",
            text: t("Passed {value1}", { value1: relativeTime(start, ws.now) }),
          }
        : {
            tone:
              start - ws.now < 86_400_000 && stillOpen(event)
                ? "accent"
                : "neutral",
            text: t("Due {value1}", { value1: relativeTime(start, ws.now) }),
          };
    const end = endTimestamp(event);
    if (end < ws.now) return { tone: "neutral", text: t("Finished") };
    if (start <= ws.now)
      return {
        tone: "accent",
        text: t("In progress, ends {value1}", {
          value1: relativeTime(end, ws.now),
        }),
      };
    return {
      tone: "neutral",
      text: t("Starts {value1}", { value1: relativeTime(start, ws.now) }),
    };
  });

  const deadlinePassed = $derived(
    !!event &&
      event.kind === "deadline" &&
      !event.dateless &&
      eventTimestamp(event) < ws.now,
  );
  const subBadge = $derived(
    event?.kind === "deadline"
      ? submissionBadge(event.submission, deadlinePassed, event.activity)
      : null,
  );
  const deadlineCourseKey = $derived(
    event?.kind === "deadline" ? courseKey(courseOf(event)) : "",
  );
  const sameCourse = $derived(
    event?.kind === "deadline"
      ? ws.upcomingDeadlines.filter(
          (other) =>
            other.id !== event.id &&
            courseKey(courseOf(other)) === deadlineCourseKey,
        )
      : [],
  );
  const courseMeetings = $derived(
    event?.kind === "deadline"
      ? ws.classes.filter(
          (item) =>
            courseKey(courseOf(item)) === deadlineCourseKey &&
            mondayOf(item.date) === mondayOf(ws.today),
        )
      : [],
  );

  function showInSchedule() {
    if (!event) return;
    ws.schedule.date = event.date;
    ws.schedule.view = event.kind === "class" ? "week" : "timeline";
    ws.sheetOpen = false;
    void goto("/schedule");
  }
  /** The class Presensi has open for check-in right now. */
  const canCheckIn = $derived(
    !!event &&
      !!ws.liveEvent &&
      ws.liveEvent.date === event.date &&
      ws.liveEvent.time === event.time &&
      ws.liveEvent.title === event.title &&
      openForCheckIn(ws.live),
  );
  function startCheckIn() {
    ws.sheetOpen = false;
    ws.checkInOpen = true;
  }
</script>

<Sheet
  bind:open={ws.sheetOpen}
  title={event?.title ?? t("Details")}
  onclosed={() => (ws.selected = null)}
>
  {#snippet header()}
    {#if event}
      <CourseTag name={courseOf(event)} />
      <span class="kind">
        <Icon
          name={event.kind === "class" ? "calendar-blank" : "flag"}
          size={14}
        />
        {event.kind === "class" ? t("Class") : t("Deadline")}
      </span>
    {/if}
  {/snippet}

  {#if event}
    {#if status}
      <div class="status">
        <Badge tone={status.tone as "accent" | "neutral"} dot
          >{status.text}</Badge
        >
      </div>
    {/if}
    <dl>
      <div>
        <dt>
          <Icon name="clock" size={16} /><span
            >{event.kind === "class" ? t("When") : t("Due")}</span
          >
        </dt>
        <dd>
          {#if event.kind === "deadline" && event.dateless}
            {t("No due date")}
          {:else}
            {formatDay(event.date, longDate)}
            <span class="sub num"
              >{#if event.kind === "deadline" && event.undated}{t(
                  "{value1} WIB · End of opening week",
                  { value1: event.time },
                )}{:else}{event.time}{event.endTime ? `–${event.endTime}` : ""} WIB{#if event.endTime}{" · "}{duration(
                    event.time,
                    event.endTime,
                  )}{/if}{/if}</span
            >
          {/if}
        </dd>
      </div>
      {#if event.kind === "deadline"}
        {#if event.activity && event.activity !== "assign"}
          <div>
            <dt>
              <Icon name="clipboard-text" size={16} /><span>{t("Type")}</span>
            </dt>
            <dd>{t(activityLabels[event.activity])}</dd>
          </div>
        {/if}
        {#if (event.activity ?? "assign") === "assign"}
          <div>
            <dt>
              <Icon name="check-circle" size={16} /><span
                >{t("Submission")}</span
              >
            </dt>
            <dd>
              {#if subBadge}<Badge tone={subBadge.tone} size="sm" dot
                  >{t(subBadge.label)}</Badge
                >{:else if ws.checkingSubmissions}<span class="sub"
                  >{t("Checking Classroom…")}</span
                >{:else}<span class="sub">{t("Not reported")}</span>{/if}
            </dd>
          </div>
        {/if}
      {/if}
      {#if event.location}
        <div>
          <dt><Icon name="map-pin" size={16} /><span>{t("Room")}</span></dt>
          <dd><span class="plate">{event.location}</span></dd>
        </div>
      {/if}
      {#if event.lecturers?.length}
        <div>
          <dt>
            <Icon name="chalkboard-teacher" size={16} /><span
              >{event.lecturers.length === 1
                ? t("Lecturer")
                : t("Lecturers")}</span
            >
          </dt>
          <dd>
            {#each event.lecturers as name (name)}<span class="lecturer"
                >{name}</span
              >{/each}
          </dd>
        </div>
      {/if}
      {#if event.kind === "deadline" ? !!event.course : !!event.course && event.course !== event.title}
        <div>
          <dt>
            <Icon name="graduation-cap" size={16} /><span>{t("Course")}</span>
          </dt>
          <dd>{event.course}</dd>
        </div>
      {/if}
    </dl>
    {#if event.description}<p class="description">
        {serviceMessage(event.description)}
      </p>{/if}
    {#if sameCourse.length}
      <section class="related" aria-labelledby="sheet-same-course">
        <h3 id="sheet-same-course">{t("Also due for this course")}</h3>
        <ul>
          {#each sameCourse as other (other.id)}
            <li>
              <button type="button" onclick={() => ws.openEvent(other)}>
                <span class="item-title">{other.title}</span>
                <span class="item-when num"
                  >{dayLabel(other.date, ws.today)}, {other.time}</span
                >
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if courseMeetings.length}
      <section class="related" aria-labelledby="sheet-meetings">
        <h3 id="sheet-meetings">{t("Class this week")}</h3>
        <ul>
          {#each courseMeetings as item (item.id)}
            <li>
              <button type="button" onclick={() => ws.openEvent(item)}>
                <span class="item-title"
                  >{formatDay(item.date, { weekday: "long" })}</span
                >
                <span class="item-when num">
                  <span
                    >{item.time}{item.endTime ? `–${item.endTime}` : ""}</span
                  >
                  {#if item.location}<span class="plate">{item.location}</span
                    >{/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}

  {#snippet footer()}
    {#if event?.kind === "class"}
      {#if canCheckIn}
        <Button variant="primary" icon="user-check" onclick={startCheckIn}
          >{t("Check in")}</Button
        >
      {/if}
      <Button
        variant={canCheckIn ? "secondary" : "primary"}
        href={classUrl}
        target="_blank"
        rel="noopener noreferrer"
        iconRight="arrow-square-out"
        title={classCourse
          ? t("Open {value1} in Classroom", { value1: classCourse.name })
          : t("Open your courses in Classroom")}
        onclick={(click: MouseEvent) => ws.openExternal(click, classUrl)}
        >{t("Go to class")}</Button
      >
      <Button
        variant={canCheckIn ? "ghost" : "secondary"}
        href={url}
        target="_blank"
        rel="noopener noreferrer"
        onclick={(click: MouseEvent) => ws.openExternal(click, url)}
        >{t("Open MIA")}</Button
      >
      {#if !canCheckIn}
        {#if materialCourse}
          <Button variant="ghost" icon="books" onclick={openMaterials}
            >{t("Materials")}</Button
          >
        {/if}
        <Button variant="ghost" icon="calendar-dots" onclick={showInSchedule}
          >{t("Show in schedule")}</Button
        >
      {/if}
    {:else if event}
      <Button
        variant="primary"
        href={url}
        target="_blank"
        rel="noopener noreferrer"
        iconRight="arrow-square-out"
        onclick={(click: MouseEvent) => ws.openExternal(click, url)}
      >
        {event.url
          ? t("Open in Classroom")
          : t("Open {value1}", { value1: source.name })}
      </Button>
      <Button variant="ghost" icon="calendar-dots" onclick={showInSchedule}
        >{t("Show in schedule")}</Button
      >
    {/if}
  {/snippet}
</Sheet>

<style>
  .kind {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }
  .status {
    margin-bottom: var(--space-4);
  }
  dl {
    display: grid;
    margin: 0;
    border-top: 1px solid var(--line);
  }
  /* Details settle in once the sheet has arrived. */
  dl > div {
    animation: rise-in var(--dur-2) var(--ease-out) both;
    animation-delay: calc(40ms + var(--row, 0) * 20ms);
  }
  dl > div:nth-child(2) {
    --row: 1;
  }
  dl > div:nth-child(3) {
    --row: 2;
  }
  dl > div:nth-child(4) {
    --row: 3;
  }
  dl > div:nth-child(5) {
    --row: 4;
  }
  dl > div:nth-child(6) {
    --row: 5;
  }
  dl > div {
    display: grid;
    grid-template-columns: 7rem minmax(0, 1fr);
    align-items: start;
    gap: var(--space-3);
    padding: var(--space-2-5, 0.625rem) 0;
    border-bottom: 1px solid var(--line);
    font-size: var(--text-sm);
  }
  dt {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    min-height: 1.25rem;
    color: var(--fg-muted);
  }
  dt > :global(.icon) {
    flex: none;
    margin-top: 0.1875rem;
  }
  dd {
    display: grid;
    gap: var(--space-0-5);
    margin: 0;
    overflow-wrap: anywhere;
  }
  .sub {
    color: var(--fg-muted);
  }
  .plate {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    height: 1.25rem;
    padding: 0 0.375rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    font: 500 var(--text-xs) / 1 var(--font-mono);
  }
  .related .plate {
    height: 1.125rem;
    padding: 0 0.3125rem;
    font-size: var(--text-2xs);
  }
  .lecturer {
    display: block;
  }
  .description {
    margin: var(--space-4) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
    line-height: 1.6;
  }
  .related {
    margin-top: var(--space-5);
  }
  .related h3 {
    margin: 0 0 var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .related ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .related li button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: 2.25rem;
    padding: var(--space-1-5) var(--space-2);
    margin-inline: calc(var(--space-2) * -1);
    width: calc(100% + var(--space-4));
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-sm);
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .related li button:hover {
    background: var(--hover);
  }
  .item-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item-when {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    flex: none;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  dd {
    justify-items: start;
  }
</style>
