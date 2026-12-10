<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { DropdownMenu } from "bits-ui";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import SearchField from "$lib/components/ui/SearchField.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import {
    addDays,
    eventTimestamp,
    itsApps,
    type AgendaEvent,
  } from "$lib/workspace/data";
  import { formatDay } from "$lib/workspace/display-format.svelte";
  import {
    courseOf,
    dayLabel,
    relativeTime,
  } from "$lib/workspace/display-format.svelte";
  import { isTyping } from "$lib/workspace/keys";
  import { MediaQuery } from "svelte/reactivity";
  import DeadlineDetail from "$lib/workspace/assignments/DeadlineDetail.svelte";
  import {
    activityIcons,
    activityLabels,
    activityPlurals,
    stillOpen,
    submissionBadge,
  } from "$lib/workspace/assignments/status";
  import type { ActivityKind } from "$lib/workspace/data";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  type Filter = "all" | "upcoming" | "past";
  const ws = getWorkspace();
  const initial = page.url.searchParams.get("filter");
  // Open on what is still due; All and Passed are a tab away.
  let filter = $state<Filter>(
    initial === "past" || initial === "all" ? initial : "upcoming",
  );
  let query = $state("");
  let search = $state<HTMLInputElement>();
  /** Classroom activity type, when more than one kind is present. */
  let kind = $state<ActivityKind | "all">("all");
  const kinds = $derived(
    [
      ...new Set(
        [...ws.deadlines, ...ws.datelessDeadlines].map(
          (event) => event.activity ?? "assign",
        ),
      ),
    ].sort(),
  );
  const words = $derived(
    query.toLocaleLowerCase().trim().split(/\s+/).filter(Boolean),
  );
  const matchesWords = (event: AgendaEvent) =>
    words.every((word) =>
      `${event.title} ${event.course} ${event.sourceCourse ?? ""}`
        .toLocaleLowerCase()
        .includes(word),
    );
  const matchesQuery = (event: AgendaEvent) =>
    (kind === "all" || (event.activity ?? "assign") === kind) &&
    matchesWords(event);
  /** What the current tab and search show, before the type filter, so each
   *  type's count matches the list it would open. */
  const inTab = $derived(
    [
      ...(filter === "past"
        ? []
        : [...ws.upcomingDeadlines, ...ws.datelessDeadlines]),
      ...(filter === "upcoming" ? [] : ws.pastDeadlines),
    ].filter(matchesWords),
  );
  const kindOptions = $derived([
    { value: "all" as const, label: t("All types") },
    ...kinds.map((value) => ({
      value,
      label: t(activityPlurals[value]),
      count: inTab.filter((e) => (e.activity ?? "assign") === value).length,
    })),
  ]);
  function clearFilters() {
    query = "";
    kind = "all";
  }
  const upcoming = $derived(ws.upcomingDeadlines.filter(matchesQuery));
  /** Open work Classroom gives no date for; listed apart, by course. */
  const dateless = $derived(ws.datelessDeadlines.filter(matchesQuery));
  const past = $derived(ws.pastDeadlines.filter(matchesQuery));
  const counts = $derived({
    all: upcoming.length + dateless.length + past.length,
    upcoming: upcoming.length + dateless.length,
    past: past.length,
  });
  const filters = $derived([
    {
      value: "upcoming" as const,
      label: t("Upcoming"),
      count: counts.upcoming,
    },
    { value: "past" as const, label: t("Passed"), count: counts.past },
    { value: "all" as const, label: t("All"), count: counts.all },
  ]);

  /** Upcoming deadlines bucketed by how soon they are due. "Next 7 days"
   *  is the same window as Today's rail and the sidebar count. */
  const groups = $derived.by(() => {
    const tomorrow = addDays(ws.today, 1);
    const weekEnd = addDays(ws.today, 7);
    const buckets: {
      id: string;
      title: string;
      items: AgendaEvent[];
      past?: boolean;
      dateless?: boolean;
    }[] = [
      { id: "today", title: t("Later today"), items: [] },
      { id: "tomorrow", title: t("Tomorrow"), items: [] },
      { id: "week", title: t("In the next 7 days"), items: [] },
      { id: "later", title: t("Later"), items: [] },
    ];
    const source = filter === "past" ? [] : upcoming;
    for (const event of source) {
      const bucket =
        event.date === ws.today
          ? 0
          : event.date === tomorrow
            ? 1
            : event.date < weekEnd
              ? 2
              : 3;
      buckets[bucket].items.push(event);
    }
    const passed = filter === "upcoming" ? [] : past;
    return [
      ...buckets,
      {
        id: "dateless",
        title: t("No due date"),
        items: filter === "all" || filter === "upcoming" ? dateless : [],
        dateless: true,
      },
      {
        id: "past",
        title: t("Passed"),
        items: passed,
        past: true,
      },
    ].filter((group) => group.items.length);
  });
  const total = $derived(
    groups.reduce((sum, group) => sum + group.items.length, 0),
  );
  const loading = $derived(ws.deadlinesLoading && !ws.deadlines.length);

  /**
   * Wide screens keep the list and the selected deadline side by side, like a
   * mail client; narrower screens open the deadline in a sheet.
   */
  const wide = new MediaQuery("(min-width: 80rem)");
  let chosenId = $state<string>();
  const listed = $derived(groups.flatMap((group) => group.items));
  const selected = $derived(
    [...ws.deadlines, ...ws.datelessDeadlines].find(
      (event) => event.id === chosenId,
    ) ?? listed[0],
  );
  function choose(item: AgendaEvent) {
    if (wide.current) chosenId = item.id;
    else ws.openEvent(item);
  }

  function onkeydown(event: KeyboardEvent) {
    if (
      event.key === "/" &&
      !isTyping(event) &&
      !ws.keyLeader &&
      !ws.checkInOpen &&
      !event.ctrlKey &&
      !event.metaKey
    ) {
      event.preventDefault();
      search?.focus();
    }
  }

  function showOnTimeline() {
    ws.schedule.view = "timeline";
    ws.schedule.classes = false;
    ws.schedule.deadlines = true;
    ws.schedule.date = undefined;
    void goto("/schedule");
  }

  function open(event: MouseEvent, item: AgendaEvent) {
    event.stopPropagation();
    ws.openExternal(event, item.url || itsApps[2].url);
  }
</script>

<svelte:window {onkeydown} />

<PageHeader title={t("Assignments")} stickyToolbar>
  {#snippet context()}
    {#if !ws.demo && ws.firstDate && ws.lastDate}
      <span
        >{formatDay(ws.firstDate, {
          day: "numeric",
          month: "short",
        })} – {formatDay(ws.lastDate, {
          day: "numeric",
          month: "short",
        })}</span
      >
    {/if}
  {/snippet}
  {#snippet actions()}
    {#if ws.demo}<Badge icon="info">{t("Sample data")}</Badge>{/if}
    <Button
      size="sm"
      variant="ghost"
      class="schedule-link"
      icon="chart-bar-horizontal"
      onclick={showOnTimeline}>{t("See in Schedule")}</Button
    >
  {/snippet}
  {#snippet toolbar()}
    <div class="status-tabs">
      <Segmented
        bind:value={filter}
        options={filters}
        label={t("Show")}
        variant="tabs"
      />
    </div>
    {#if kinds.length > 1}
      <!-- Wide: every type at a glance. Narrow: one menu on the tabs row. -->
      <div class="types">
        <Segmented bind:value={kind} options={kindOptions} label={t("Type")} />
      </div>
      <DropdownMenu.Root>
        <DropdownMenu.Trigger class="type-menu">
          {kindOptions.find((option) => option.value === kind)?.label ??
            t("All types")}
          <Icon name="caret-down" size={12} />
        </DropdownMenu.Trigger>
        <DropdownMenu.Portal>
          <DropdownMenu.Content
            class="ui-menu"
            align="end"
            sideOffset={6}
            style="min-width: 11rem"
          >
            <DropdownMenu.RadioGroup
              value={kind}
              onValueChange={(value) => (kind = value as typeof kind)}
            >
              <DropdownMenu.GroupHeading class="ui-menu-label"
                >{t("Type")}</DropdownMenu.GroupHeading
              >
              {#each kindOptions as option (option.value)}
                <DropdownMenu.RadioItem
                  class="ui-menu-item"
                  value={option.value}
                >
                  {#snippet children({ checked })}
                    {option.label}
                    {#if "count" in option}<span class="menu-count num"
                        >{option.count}</span
                      >{/if}
                    {#if checked}<Icon
                        name="check"
                        size={14}
                        weight="bold"
                        class="trail"
                      />{/if}
                  {/snippet}
                </DropdownMenu.RadioItem>
              {/each}
            </DropdownMenu.RadioGroup>
          </DropdownMenu.Content>
        </DropdownMenu.Portal>
      </DropdownMenu.Root>
    {/if}
    <div class="search">
      <SearchField
        bind:value={query}
        bind:ref={search}
        label={t("Filter assignments")}
        placeholder={t("Filter by title or course")}
        shortcut="/"
      />
    </div>
  {/snippet}
</PageHeader>

<div class="content">
  <SyncNotices services={["classroom"]} />

  {#if loading}
    <div class="list" role="status" aria-label={t("Loading deadlines")}>
      {#each [70, 52, 64, 45] as width (width)}
        <div class="skeleton-row">
          <span class="skeleton" style="width: 2.25rem; height: 1.125rem"
          ></span>
          <span class="skeleton" style="width: {width}%; height: 1rem"></span>
          <span
            class="skeleton"
            style="width: 6rem; height: 1rem; margin-left: auto"
          ></span>
        </div>
      {/each}
    </div>
  {:else if !ws.deadlinesReady}
    <div class="list">
      <EmptyState icon="cloud-slash" title={t("Deadlines are unavailable")}>
        {t("Classroom didn't load.")}
      </EmptyState>
    </div>
  {:else if !total && ws.classroomDetailsLoading}
    <div class="list" role="status">
      <p class="foot">{t("Checking Classroom for more deadlines…")}</p>
    </div>
  {:else if !total}
    <div class="list">
      {#if words.length}
        <EmptyState icon="magnifying-glass" title={t("No assignments match")}>
          {kind === "all"
            ? t("Nothing matches “{query}”.", {
                query: query.trim(),
              })
            : t("Nothing matches “{query}” in {type}.", {
                query: query.trim(),
                type: t(activityPlurals[kind]).toLocaleLowerCase(),
              })}
          {#snippet action()}
            <Button size="sm" variant="secondary" onclick={clearFilters}
              >{t("Clear filters")}</Button
            >
          {/snippet}
        </EmptyState>
      {:else if kind !== "all"}
        <EmptyState
          icon="calendar-check"
          title={t("No {value1} here", {
            value1: t(activityPlurals[kind]).toLocaleLowerCase(),
          })}
        >
          {filter === "past"
            ? t("None passed this semester.")
            : filter === "upcoming"
              ? t("None are still to come.")
              : t("Classroom lists none this semester.")}
          {#snippet action()}
            <Button size="sm" variant="secondary" onclick={() => (kind = "all")}
              >{t("Show all types")}</Button
            >
          {/snippet}
        </EmptyState>
      {:else if filter === "past"}
        <EmptyState
          icon="calendar-check"
          title={t("No deadlines passed recently")}
        />
      {:else}
        <EmptyState icon="calendar-check" title={t("Nothing due")}>
          {t("No upcoming deadlines.")}
        </EmptyState>
      {/if}
    </div>
  {:else}
    <div class="split" class:wide={wide.current}>
      <div class="main">
        <div class="list">
          {#each groups as group, groupIndex (group.id)}
            <section class="group" aria-labelledby={`group-${group.id}`}>
              <h2 id={`group-${group.id}`}>
                {group.title}<span class="n num">{group.items.length}</span>
              </h2>
              <ul>
                {#each group.items as item, index (item.id)}
                  {@const left = group.dateless
                    ? Infinity
                    : eventTimestamp(item) - ws.now}
                  {@const urgent =
                    !group.past && left < 86_400_000 && stillOpen(item)}
                  {@const badge = submissionBadge(
                    item.submission,
                    !!group.past,
                    item.activity,
                  )}
                  <li
                    class="enter"
                    style:--i={groupIndex * 2 + index}
                    class:past={group.past}
                    class:done={!group.past && !stillOpen(item)}
                    class:soon={urgent}
                  >
                    <button
                      type="button"
                      class="row"
                      class:selected={wide.current && selected?.id === item.id}
                      aria-current={wide.current && selected?.id === item.id
                        ? "true"
                        : undefined}
                      onclick={() => choose(item)}
                    >
                      <span class="glyph" aria-hidden="true">
                        {#if item.submission === "submitted"}<Icon
                            name="check-circle"
                            weight="fill"
                            size={16}
                          />{:else if item.activity && item.activity !== "assign"}<Icon
                            name={activityIcons[item.activity]}
                            size={16}
                          />{:else if group.dateless}<Icon
                            name="calendar-blank"
                            size={16}
                          />{:else if group.past}<Icon
                            name="check-circle"
                            size={16}
                          />{:else if left < 86_400_000}<Icon
                            name="clock-countdown"
                            weight="fill"
                            size={16}
                          />{:else}<Icon name="clock" size={16} />{/if}
                      </span>
                      <span class="what">
                        <span class="title">{item.title}</span>
                        <span class="course facts">
                          <span class="fact-course"
                            ><CourseTag
                              name={courseOf(item)}
                              size="sm"
                            />{item.course}</span
                          >
                          {#if item.activity && item.activity !== "assign"}<span
                              >{t(activityLabels[item.activity])}</span
                            >{/if}
                          {#if item.undated && !item.dateless}<span
                              >{t("End of week (no date)")}</span
                            >{/if}
                          {#if badge}<span class="fact-plain"
                              ><Badge tone={badge.tone} size="sm" dot
                                >{t(badge.label)}</Badge
                              ></span
                            >{/if}
                        </span>
                      </span>
                      {#if !group.dateless}<span class="when num">
                          <span class="date"
                            >{dayLabel(item.date, ws.today)}, {item.time}</span
                          >
                          <span class="rel" class:soon={urgent}
                            >{group.past
                              ? t("Passed ")
                              : t("Due ")}{relativeTime(
                              eventTimestamp(item),
                              ws.now,
                            )}</span
                          >
                        </span>{/if}
                    </button>
                    <a
                      class="open"
                      href={item.url || itsApps[2].url}
                      target="_blank"
                      rel="noopener noreferrer"
                      aria-label={t("Open {value1} in Classroom", {
                        value1: item.title,
                      })}
                      title={t("Open in Classroom")}
                      onclick={(event) => open(event, item)}
                      ><Icon name="arrow-square-out" size={16} /></a
                    >
                  </li>
                {/each}
              </ul>
            </section>
          {/each}
        </div>
        {#if ws.checkingSubmissions}
          <p class="foot">{t("Checking submission status…")}</p>
        {/if}
      </div>
      {#if wide.current && selected}
        <aside class="pane" aria-label={t("Selected deadline")}>
          {#key selected.id}
            <DeadlineDetail
              event={selected}
              onselect={(other) => (chosenId = other.id)}
            />
          {/key}
        </aside>
      {/if}
    </div>
  {/if}
  <p class="sr-only" aria-live="polite">
    {#if words.length || kind !== "all"}
      {t(total === 1 ? "{count} match" : "{count} matches", { count: total })}
    {/if}
  </p>
</div>

<style>
  .status-tabs :global(.tabs) {
    border-bottom: 0;
  }
  /* The tabs reach down to the header's rule, but their labels sit on the
     row's centre line with the type filter and the search field. */
  @media (min-width: 48rem) {
    .status-tabs {
      display: flex;
      align-self: stretch;
      margin-bottom: calc(var(--space-2) * -1);
    }
    .status-tabs :global(.tabs button) {
      height: auto;
      padding-bottom: var(--space-2);
    }
  }
  .search {
    flex: 0 1 18rem;
    min-width: 11rem;
    width: min(18rem, 100%);
    margin-inline-start: auto;
  }
  /* A hairline sets the type filter apart from the tabs, as in Schedule. */
  .types {
    margin-inline-start: var(--space-2);
    padding-inline-start: var(--space-3);
    border-inline-start: 1px solid var(--line);
  }
  :global(.type-menu) {
    display: none;
    align-items: center;
    gap: var(--space-1);
    height: 1.75rem;
    margin-inline-start: auto;
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    font: 500 var(--text-sm) / 1 var(--font-sans);
  }
  :global(.type-menu:hover),
  :global(.type-menu[data-state="open"]) {
    background: var(--hover);
    color: var(--fg);
  }
  .menu-count {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .content {
    display: grid;
    gap: var(--space-4);
    max-width: 128rem;
    padding: var(--space-4) var(--page-gutter) 0;
  }
  /* List kept to a readable width; the panel takes the rest. */
  .split.wide {
    display: grid;
    grid-template-columns: minmax(0, 56rem) minmax(22rem, 1fr);
    align-items: start;
    gap: var(--space-5);
  }
  .main {
    display: grid;
    align-content: start;
    gap: var(--space-4);
  }
  .pane {
    display: grid;
    gap: var(--space-4);
    position: sticky;
    top: calc(var(--header-height) + 3.5rem);
  }
  .row.selected {
    background: var(--active);
  }
  .list {
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow: hidden;
  }
  .skeleton-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-4);
  }
  .skeleton-row + .skeleton-row {
    border-top: 1px solid var(--line);
  }
  .group + .group {
    border-top: 1px solid var(--line);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2) var(--space-4);
    border-bottom: 1px solid var(--line);
    background: var(--surface-2);
    font-size: var(--text-xs);
    font-weight: 600;
  }
  .n {
    color: var(--fg-muted);
    font-weight: 500;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    position: relative;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  .row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: 3.5rem;
    padding: var(--space-2) 3.25rem var(--space-2) var(--space-4);
    border: 0;
    background: transparent;
    color: var(--fg);
    text-align: start;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .row:hover {
    background: var(--hover);
  }
  .row:focus-visible {
    outline-offset: -2px;
  }
  .glyph {
    display: grid;
    color: var(--fg-muted);
  }
  .soon .glyph {
    color: var(--accent);
  }
  .what {
    display: grid;
    gap: 0.1875rem;
    min-width: 0;
  }
  .title {
    overflow: hidden;
    font-size: var(--text-base);
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .course {
    row-gap: var(--space-0-5);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .when {
    display: grid;
    justify-items: end;
    gap: 0.125rem;
    font-size: var(--text-sm);
    white-space: nowrap;
  }
  .rel {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .rel.soon {
    color: var(--accent-ink);
    font-weight: 500;
  }
  .past .title,
  .past .date,
  .done .title,
  .done .date {
    color: var(--fg-muted);
  }
  .open {
    position: absolute;
    top: 50%;
    right: var(--space-2);
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    translate: 0 -50%;
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    opacity: 0.35;
    transition:
      opacity var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  li:hover .open,
  .open:focus-visible {
    opacity: 1;
  }
  .open:hover {
    background: var(--active);
    color: var(--fg);
  }
  .foot {
    margin: 0;
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  @media (hover: none) {
    .open {
      opacity: 1;
    }
  }
  @media (pointer: coarse) {
    :global(.type-menu) {
      min-height: var(--target-touch);
    }
    .open {
      width: var(--target-touch);
      height: var(--target-touch);
    }
  }
  @media (max-width: 40rem) {
    :global(.btn.schedule-link) {
      display: none;
    }
  }
  @media (max-width: 64rem) {
    .types {
      display: none;
    }
    :global(.type-menu) {
      display: inline-flex;
      margin-inline-start: 0;
    }
  }
  /* Phones: the tabs take the first row and draw the rule across it; the
     type menu shares the second row with the search field instead of
     sitting alone on a row of its own. */
  @media (max-width: 47.99rem) {
    .status-tabs {
      flex: 1 1 100%;
    }
    .status-tabs :global(.tabs) {
      display: flex;
      border-bottom: 1px solid var(--line);
    }
    .search {
      flex: 1 1 0;
      order: 1;
      min-width: 0;
      width: auto;
    }
    :global(.type-menu) {
      order: 2;
      flex: none;
      margin-inline-start: 0;
      min-height: 2.25rem;
    }
    .row {
      grid-template-columns: minmax(0, 1fr);
      padding-left: var(--space-4);
    }
    .glyph {
      display: none;
    }
    .when {
      justify-items: start;
      grid-auto-flow: column;
      justify-content: start;
      gap: var(--space-2);
      font-size: var(--text-xs);
    }
  }
</style>
