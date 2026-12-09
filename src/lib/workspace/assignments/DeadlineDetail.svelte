<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { courseKey } from "$lib/components/course/courses.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { eventTimestamp, itsApps, mondayOf, type AgendaEvent } from "../data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import {
    courseOf,
    dayLabel,
    longDate,
    relativeTime,
  } from "$lib/workspace/display-format.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { activityLabels, stillOpen, submissionBadge } from "./status";

  /**
   * The selected deadline beside the list on wide screens: when it is due,
   * what else is due for the same course, and when that course meets.
   */
  let {
    event,
    onselect,
  }: { event: AgendaEvent; onselect: (event: AgendaEvent) => void } = $props();
  const ws = getWorkspace();

  const due = $derived(eventTimestamp(event));
  const passed = $derived(!event.dateless && due < ws.now);
  const url = $derived(event.url || itsApps[2].url);
  const badge = $derived(
    submissionBadge(event.submission, passed, event.activity),
  );
  const key = $derived(courseKey(courseOf(event)));
  const sameCourse = $derived(
    ws.upcomingDeadlines.filter(
      (other) => other.id !== event.id && courseKey(courseOf(other)) === key,
    ),
  );
  /** Matching by course name across Classroom and MIA; only shown when it matches. */
  const meetings = $derived(
    ws.classes.filter(
      (item) =>
        courseKey(courseOf(item)) === key &&
        mondayOf(item.date) === mondayOf(ws.today),
    ),
  );
</script>

<article class="detail" aria-labelledby="deadline-title">
  <header>
    <span class="course">
      <CourseTag name={courseOf(event)} />
      <span>{event.course || "Classroom"}</span>
    </span>
    <h2 id="deadline-title">{event.title}</h2>
    {#if event.dateless}<Badge tone="neutral">{t("No due date")}</Badge
      >{:else}<Badge
        tone={passed
          ? "neutral"
          : due - ws.now < 86_400_000 && stillOpen(event)
            ? "accent"
            : "neutral"}
        dot
      >
        {passed
          ? t("Passed {value1}", { value1: relativeTime(due, ws.now) })
          : t("Due {value1}", { value1: relativeTime(due, ws.now) })}
      </Badge>{/if}
  </header>

  <dl>
    <div>
      <dt><Icon name="clock" size={16} />{t("Due")}</dt>
      <dd>
        {#if event.dateless}{t("No due date")}{:else}{formatDay(
            event.date,
            longDate,
          )}
          <span class="sub num"
            >{event.undated
              ? t("{value1} WIB · End of opening week", {
                  value1: event.time,
                })
              : `${event.time} WIB`}</span
          >{/if}
      </dd>
    </div>
    {#if event.activity && event.activity !== "assign"}
      <div>
        <dt><Icon name="clipboard-text" size={16} />{t("Type")}</dt>
        <dd>{t(activityLabels[event.activity])}</dd>
      </div>
    {/if}
    {#if (event.activity ?? "assign") === "assign"}
      <div>
        <dt><Icon name="check-circle" size={16} />{t("Submission")}</dt>
        <dd>
          {#if badge}<Badge tone={badge.tone} size="sm" dot
              >{t(badge.label)}</Badge
            >{:else if ws.checkingSubmissions}<span class="sub"
              >{t("Checking Classroom…")}</span
            >{:else}<span class="sub">{t("Not reported")}</span>{/if}
        </dd>
      </div>
    {/if}
  </dl>

  {#if event.description}<p class="description">{event.description}</p>{/if}

  <div class="actions">
    <Button
      variant="primary"
      href={url}
      target="_blank"
      rel="noopener noreferrer"
      iconRight="arrow-square-out"
      onclick={(click: MouseEvent) => ws.openExternal(click, url)}
      >{t("Open in Classroom")}</Button
    >
  </div>

  {#if sameCourse.length}
    <section aria-labelledby="same-course">
      <h3 id="same-course">{t("Also due for this course")}</h3>
      <ul>
        {#each sameCourse as other (other.id)}
          <li>
            <button type="button" onclick={() => onselect(other)}>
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

  {#if meetings.length}
    <section aria-labelledby="meetings">
      <h3 id="meetings">{t("Class this week")}</h3>
      <ul>
        {#each meetings as item (item.id)}
          <li>
            <button type="button" onclick={() => ws.openEvent(item)}>
              <span class="item-title"
                >{formatDay(item.date, { weekday: "long" })}</span
              >
              <span class="item-when num">
                <span>{item.time}{item.endTime ? `–${item.endTime}` : ""}</span>
                {#if item.location}<span class="plate">{item.location}</span
                  >{/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</article>

<style>
  .detail {
    display: grid;
    gap: var(--space-5);
    padding: var(--space-5);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    animation: rise-in 240ms var(--ease-out) both;
  }
  header {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
  }
  .course {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.01em;
    overflow-wrap: anywhere;
  }
  dl {
    display: grid;
    margin: 0;
    border-top: 1px solid var(--line);
  }
  dl > div {
    display: grid;
    grid-template-columns: 7.75rem minmax(0, 1fr);
    align-items: start;
    gap: var(--space-3);
    padding: var(--space-2-5) 0;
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
    justify-items: start;
    gap: var(--space-0-5);
    margin: 0;
  }
  .sub {
    color: var(--fg-muted);
  }
  .description {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
    line-height: 1.6;
  }
  h3 {
    margin: 0 0 var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li button {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-1-5) var(--space-2);
    margin-inline: calc(var(--space-2) * -1);
    width: calc(100% + var(--space-4));
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-sm);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  li button:hover {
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
  .plate {
    display: inline-flex;
    align-items: center;
    height: 1.125rem;
    padding: 0 0.3125rem;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xs);
    background: var(--surface);
    color: var(--fg);
    font: 500 var(--text-2xs) / 1 var(--font-mono);
  }
</style>
