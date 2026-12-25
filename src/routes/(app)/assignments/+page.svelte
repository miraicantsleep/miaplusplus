<script lang="ts">
  import { tick } from "svelte";
  import { DropdownMenu } from "bits-ui";
  import { MediaQuery } from "svelte/reactivity";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { t } from "$lib/i18n/locale.svelte";
  import { courseText } from "$lib/components/course/courses.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import SearchField from "$lib/components/ui/SearchField.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import DeadlineList from "$lib/workspace/assignments/DeadlineList.svelte";
  import {
    countIn,
    deadlineGroups,
    groupsInTab,
    type DeadlineTab,
  } from "$lib/workspace/assignments/groups";
  import { activityPlurals, kindOf } from "$lib/workspace/assignments/status";
  import type { ActivityKind, AgendaEvent } from "$lib/workspace/data";
  import { courseOf, formatDay } from "$lib/workspace/display-format.svelte";
  import { backToSearch, pageShortcut } from "$lib/workspace/keys";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /** Every Classroom deadline of the semester in one list, soonest first. */
  const ws = getWorkspace();

  const initial = page.url.searchParams.get("filter");
  // Open on what is still due; Passed and All are a tab away.
  let tab = $state<DeadlineTab>(
    initial === "past" || initial === "all" ? initial : "upcoming",
  );
  let type = $state<ActivityKind | "all">("all");
  let query = $state("");
  let search = $state<HTMLInputElement>();
  /** The search takes what the tabs and the type leave, and its hint says as
   *  much as fits in that. */
  let searchWidth = $state(0);

  const words = $derived(
    query.toLocaleLowerCase().trim().split(/\s+/).filter(Boolean),
  );
  /** By title, or by anything its course goes by. */
  function found(event: AgendaEvent) {
    const course = courseText(
      courseOf(event),
      event.course,
      event.sourceCourse,
    );
    const text = `${event.title} ${course}`.toLocaleLowerCase();
    return words.every((word) => text.includes(word));
  }

  const everything = $derived(
    deadlineGroups(
      ws.upcomingDeadlines,
      ws.datelessDeadlines,
      ws.pastDeadlines,
      ws.today,
    ),
  );
  /** What a tab and a type show together, within the search. The counts come
   *  from here too, so each one matches the list it opens. */
  const listed = (tab: DeadlineTab, type: ActivityKind | "all") =>
    groupsInTab(
      everything,
      tab,
      (event) => (type === "all" || kindOf(event) === type) && found(event),
    );
  const groups = $derived(listed(tab, type));
  const total = $derived(countIn(groups));
  const tabs = $derived(
    (
      [
        ["upcoming", "Upcoming"],
        ["past", "Passed"],
        ["all", "All"],
      ] as const
    ).map(([value, label]) => ({
      value,
      label: t(label),
      // Nothing to count yet is not the same as none.
      count: ws.deadlinesReady ? countIn(listed(value, type)) : null,
    })),
  );
  const kinds = $derived.by(() => {
    const present = new Set(
      everything.flatMap((group) => group.items.map(kindOf)),
    );
    return (Object.keys(activityPlurals) as ActivityKind[]).filter((kind) =>
      present.has(kind),
    );
  });
  const typeName = (type: ActivityKind | "all") =>
    t(type === "all" ? "All types" : activityPlurals[type]);

  function clearFilters() {
    query = "";
    type = "all";
    backToSearch(search);
  }

  const roomy = new MediaQuery("(min-width: 48rem)");
  /** A phone keeps the search and the type behind a button until they are
   *  asked for, and closing them shows everything again. */
  let filtering = $state(false);
  const filters = $derived(
    roomy.current || filtering || !!query || type !== "all",
  );
  function toggleFilters() {
    filtering = !filters;
    if (!filtering) clearFilters();
  }

  /** "/" goes to the search, and brings it out where it is put away. */
  async function onkeydown(event: KeyboardEvent) {
    if (event.key !== "/" || !pageShortcut(event, ws)) return;
    event.preventDefault();
    if (!filters) toggleFilters();
    await tick();
    search?.focus();
  }

  /** A phone has this for each deadline, in the event sheet. */
  function showInSchedule() {
    ws.showSchedule({ view: "timeline", only: "deadlines" });
    void goto("/schedule");
  }

  const shortDate = (date: string) =>
    formatDay(date, { day: "numeric", month: "short" });
</script>

<svelte:window {onkeydown} />

{#snippet toSchedule()}
  <div class="to-schedule">
    <Button
      size="sm"
      variant="ghost"
      icon="chart-bar-horizontal"
      onclick={showInSchedule}>{t("See in Schedule")}</Button
    >
  </div>
{/snippet}

<PageHeader
  title={t("Assignments")}
  actions={roomy.current ? toSchedule : undefined}
>
  {#snippet context()}
    {#if ws.checkingSubmissions}
      <span>{t("Checking submission status…")}</span>
    {:else if ws.deadlinesReady && ws.firstDate && ws.lastDate}
      <span class="num"
        >{shortDate(ws.firstDate)} – {shortDate(ws.lastDate)}</span
      >
    {/if}
  {/snippet}
  {#snippet toolbar()}
    <div class="tab-row">
      <div class="tabs-only no-bar">
        <Segmented
          bind:value={tab}
          options={tabs}
          label={t("Show")}
          variant="tabs"
        />
      </div>
      {#if !roomy.current}
        <IconButton
          icon="funnel-simple"
          label={t("Filter")}
          aria-expanded={filters}
          onclick={toggleFilters}
        />
      {/if}
    </div>
    <div class="search" hidden={!filters} bind:clientWidth={searchWidth}>
      <SearchField
        bind:value={query}
        bind:ref={search}
        label={t("Filter assignments")}
        placeholder={searchWidth > 244
          ? t("Filter by title or course")
          : t("Filter assignments")}
        shortcut="/"
      />
    </div>
    {#if filters && kinds.length > 1}
      <DropdownMenu.Root>
        <DropdownMenu.Trigger>
          {#snippet child({ props })}
            <Button {...props} iconRight="caret-down">
              <span class="sr-only">{t("Type")}:</span>
              {typeName(type)}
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
            <DropdownMenu.RadioGroup
              value={type}
              onValueChange={(value) => (type = value as typeof type)}
            >
              <DropdownMenu.GroupHeading class="ui-menu-label"
                >{t("Type")}</DropdownMenu.GroupHeading
              >
              {#each ["all", ...kinds] as const as value (value)}
                <DropdownMenu.RadioItem class="ui-menu-item" {value}>
                  {#snippet children({ checked })}
                    {typeName(value)}
                    {#if value !== "all"}
                      <span class="count num"
                        >{countIn(listed(tab, value))}</span
                      >
                    {/if}
                    {#if checked}<Icon
                        name="check"
                        size={18}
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
  {/snippet}
</PageHeader>

<div class={["page-body", { "under-tabs": !filters }]}>
  <SyncNotices services={["classroom"]} />

  {#if ws.deadlinesLoading}
    <RowSkeletons label={t("Loading deadlines")} count={6} />
  {:else if !ws.deadlinesReady}
    <EmptyState icon="cloud-slash" title={t("Deadlines are unavailable")}>
      {t("Classroom didn't load.")}
    </EmptyState>
  {:else if total}
    <DeadlineList {groups} />
  {:else if ws.classroomDetailsLoading}
    <div role="status">
      <EmptyState
        icon="calendar-check"
        title={t("Checking Classroom for more deadlines…")}
      />
    </div>
  {:else if words.length}
    <EmptyState icon="magnifying-glass" title={t("No assignments match")}>
      {type === "all"
        ? t("Nothing matches “{query}”.", { query: query.trim() })
        : t("Nothing matches “{query}” in {type}.", {
            query: query.trim(),
            type: t(activityPlurals[type]).toLocaleLowerCase(),
          })}
      {#snippet action()}
        <Button onclick={clearFilters}>{t("Clear filters")}</Button>
      {/snippet}
    </EmptyState>
  {:else if type !== "all"}
    <EmptyState
      icon="calendar-check"
      title={t("No {value1} here", {
        value1: t(activityPlurals[type]).toLocaleLowerCase(),
      })}
    >
      {tab === "past"
        ? t("None passed this semester.")
        : tab === "upcoming"
          ? t("None are still to come.")
          : t("Classroom lists none this semester.")}
      {#snippet action()}
        <Button onclick={clearFilters}>{t("Show all types")}</Button>
      {/snippet}
    </EmptyState>
  {:else if tab === "past"}
    <EmptyState icon="calendar-check" title={t("No passed deadlines")}>
      {t("Deadlines move here once they pass.")}
    </EmptyState>
  {:else}
    <EmptyState icon="calendar-check" title={t("Nothing due")}>
      {t("No upcoming deadlines.")}
    </EmptyState>
  {/if}

  <p class="sr-only" aria-live="polite">
    {#if words.length || type !== "all"}
      {t(total === 1 ? "{count} match" : "{count} matches", { count: total })}
    {/if}
  </p>
</div>

<style>
  .search {
    flex: 1;
    min-width: 0;
  }
  .count {
    color: var(--fg-muted);
  }
  /* Its label ends where the column does. */
  .to-schedule {
    margin-inline-end: calc(var(--space-2-5) * -1 - 1px);
  }
  .tab-row,
  .tabs-only {
    display: flex;
  }
  .tab-row :global(.tabs) {
    border-bottom: 0;
  }
  /* The tabs stand on the header's rule, with their labels level with the
     search beside them. */
  @media (min-width: 48rem) {
    .tab-row {
      align-self: stretch;
      margin-block-end: calc(var(--space-4) * -1);
      margin-inline-end: var(--space-3);
    }
    .tab-row :global(.tabs button) {
      height: auto;
      padding-bottom: var(--space-4);
    }
  }
  /* On a phone they have a row of their own, on a rule from edge to edge like
     the top bar's, which ends on the button for the filters. Their counts
     stand bare, or the longer Indonesian names would not all fit. With large
     text the tabs scroll by themselves, so the page never does; their padding
     leaves room for the focus ring. */
  @media (max-width: 47.99rem) {
    .tab-row {
      flex: none;
      align-items: center;
      width: calc(100% + 2 * var(--page-gutter));
      margin: calc(var(--space-3) * -1) calc(var(--page-gutter) * -1) 0;
      padding-inline-end: calc(
        var(--page-gutter) - (var(--control-md) - 1.25rem) / 2
      );
      box-shadow: inset 0 -1px var(--line);
    }
    /* With the filters put away their rule is the edge of the whole bar, or
       a second one would show under it once the bar sticks. The space that
       leaves the bar goes to the list. */
    .tab-row:has(+ [hidden]) {
      margin-bottom: calc(var(--space-3) * -1 - 1px);
    }
    .page-body.under-tabs {
      padding-top: var(--space-5);
    }
    .tabs-only {
      flex: 1;
      min-width: 0;
      padding-block: var(--space-0-5);
      padding-inline: var(--page-gutter) var(--space-1);
      overflow-x: auto;
    }
    .tab-row :global(.tabs) {
      gap: var(--space-5);
      max-width: none;
    }
    .tab-row :global(.tabs .count) {
      min-width: 0;
      padding: 0;
      background: none;
    }
    .tab-row :global(.tabs .indicator) {
      bottom: calc(var(--space-0-5) * -1);
    }
  }
</style>
