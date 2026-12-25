<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import { addDays, eventTimestamp } from "../data";
  import {
    courseOf,
    endTimestamp,
    formatDay,
    relativeTime,
    timeLeft,
    timeRange,
  } from "../display-format.svelte";
  import LiveCheckIn from "../presensi/LiveCheckIn.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import DayRibbon from "./DayRibbon.svelte";
  import type { Overview } from "./overview";

  /**
   * The one thing to know first, over the day drawn to scale: the class that
   * is on, or the next class or deadline. Presensi's code is asked for here,
   * because it is the one action that cannot wait.
   */
  let { lead, loading }: { lead: Overview["lead"]; loading: boolean } =
    $props();
  const ws = getWorkspace();

  /** What the item is to the student right now. */
  const status = $derived.by(() => {
    if (!lead) return "";
    const { event, state } = lead;
    if (state === "now") return t("On now");
    if (state === "next")
      return event.kind === "class" ? t("Next class") : t("Next deadline");
    return t("{value1}. Next class {value2}", {
      value1: ws.calendarEvents.some(
        (item) => item.kind === "class" && item.date === ws.today,
      )
        ? t("No more classes today")
        : t("No classes today"),
      value2:
        event.date === addDays(ws.today, 1)
          ? t("Tomorrow").toLocaleLowerCase()
          : formatDay(event.date, {
              weekday: "long",
              day: "numeric",
              month: "short",
            }),
    });
  });
  const countdown = $derived.by(() => {
    if (!lead) return "";
    const { event, state } = lead;
    return state === "now"
      ? timeLeft(endTimestamp(event), ws.now)
      : relativeTime(eventTimestamp(event), ws.now);
  });
  const today = $derived(
    ws.calendarEvents.filter((event) => event.date === ws.today),
  );
</script>

<section class="panel lead" aria-labelledby="lead-title">
  {#if loading}
    <h2 id="lead-title" class="sr-only">{t("Loading today's schedule")}</h2>
    <div class="open waiting" aria-hidden="true">
      <span class="skeleton" style="width: 55%; height: 2rem"></span>
      <span class="skeleton" style="width: 35%; height: 1.125rem"></span>
    </div>
  {:else if lead}
    <!-- A button can't hold a heading, so the heading is read first and the
         button repeats it visually. -->
    <h2 id="lead-title" class="sr-only">{status}: {lead.event.title}</h2>
    <button
      type="button"
      class="open"
      onclick={() => lead && ws.openEvent(lead.event)}
    >
      <span class="what">
        <span class="name">
          <CourseTag name={courseOf(lead.event)} />
          <span class="title">{lead.event.title}</span>
        </span>
        <span class="facts num">
          <span class="status" class:later={lead.state === "later"}
            >{status}</span
          >
          <span
            >{lead.event.kind === "deadline"
              ? t("Due {value1} WIB", { value1: lead.event.time })
              : `${timeRange(lead.event)} WIB`}</span
          >
          {#if lead.event.location}
            <span><span class="plate small">{lead.event.location}</span></span>
          {:else if lead.event.kind === "deadline" && lead.event.course}
            <span>{lead.event.course}</span>
          {/if}
        </span>
      </span>
      <span class="countdown num">{countdown}</span>
    </button>
  {:else}
    <div class="what">
      <h2 id="lead-title" class="title">
        {ws.classesReady
          ? t("No classes left this semester")
          : t("Your timetable is unavailable")}
      </h2>
      {#if !ws.classesReady}
        <span>
          {t("MIA did not load. Use the notice above to try again.")}
        </span>
      {/if}
    </div>
  {/if}
  <LiveCheckIn named={lead?.event.title} />
  {#if !loading && today.length}
    <DayRibbon
      events={today}
      now={ws.now}
      onselect={(event) => ws.openEvent(event)}
    />
  {/if}
</section>

<style>
  .lead {
    display: grid;
    gap: var(--space-5);
  }
  /* The time left stands beside the title, or over one that needs the whole
     width: what does not fit wraps, and the line it takes is the first. */
  .open {
    display: flex;
    flex-wrap: wrap-reverse;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-6);
    width: calc(100% + var(--space-6));
    margin: calc(var(--space-3) * -1);
    padding: var(--space-3);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  button.open:active {
    background: var(--hover);
  }
  @media (hover: hover) {
    button.open:hover {
      background: var(--hover);
    }
  }
  .waiting {
    display: grid;
    gap: var(--space-3);
  }
  .what {
    display: grid;
    flex: 1 1 auto;
    gap: var(--space-2);
    min-width: 0;
    color: var(--fg-muted);
    font-size: var(--text-base);
  }
  /* Only the title asks for width; its facts take what that leaves. */
  .what > .facts {
    contain: inline-size;
  }
  /* The tag sits level with the title's first line when a long name wraps. */
  .name {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    min-width: 0;
  }
  .name :global(.tag) {
    margin-top: calc((1.2 * var(--text-xl) - 1.75rem) / 2);
  }
  .title {
    min-width: 0;
    margin: 0;
    color: var(--fg);
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }
  .status {
    color: var(--accent-ink);
    font-weight: 500;
  }
  /* Blue is for now and next today; a later day reads in plain ink. */
  .status.later {
    color: var(--fg);
  }
  .countdown {
    flex: none;
    font-size: var(--text-xl);
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  .countdown::first-letter {
    text-transform: uppercase;
  }
  /* A phone leads with how long is left. */
  @media (max-width: 47.99rem) {
    .open {
      flex-flow: column-reverse nowrap;
      align-items: stretch;
    }
    .countdown {
      font-size: var(--text-lg);
    }
  }
</style>
