<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import { toast } from "svelte-sonner";
  import registry from "virtual:phosphor-icons";
  import AppearanceMenu from "$lib/components/AppearanceMenu.svelte";
  import Brand from "$lib/components/Brand.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import {
    lineStyle,
    registerCourses,
  } from "$lib/components/course/courses.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import Dialog from "$lib/components/ui/Dialog.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon, { type IconName } from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import Kbd from "$lib/components/ui/Kbd.svelte";
  import Meter from "$lib/components/ui/Meter.svelte";
  import Notice from "$lib/components/ui/Notice.svelte";
  import SearchField from "$lib/components/ui/SearchField.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import Sheet from "$lib/components/ui/Sheet.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import ToggleChip from "$lib/components/ui/ToggleChip.svelte";
  import MeetingKey from "$lib/workspace/presensi/MeetingKey.svelte";
  import MeetingMarks from "$lib/workspace/presensi/MeetingMarks.svelte";
  import type { MeetingStatus } from "$lib/workspace/presensi/meetings";

  const surfaces = $derived([
    ["--bg", t("Window")],
    ["--bg-sidebar", t("Sidebar")],
    ["--surface", t("Raised")],
    ["--surface-2", t("Sunken")],
    ["--hover", t("Hover")],
    ["--active", t("Selected")],
    ["--line", t("Hairline")],
    ["--line-strong", t("Divider")],
    ["--control-edge", t("Control edge")],
  ]);
  const inks = $derived([
    ["--fg", t("Text")],
    ["--fg-muted", t("Secondary text")],
    ["--primary", t("Primary action")],
    ["--accent", t("Accent")],
    ["--accent-soft", t("Accent tint")],
    ["--danger", t("Danger")],
    ["--warning", t("Warning")],
    ["--success", t("Success")],
  ]);
  const type = $derived([
    ["--text-2xl", t("40 / What a page leads with")],
    ["--text-xl", t("30 / Page title")],
    ["--text-lg", t("24 / Figures, panel titles")],
    ["--text-md", t("18 / Section headings")],
    ["--text-base", t("16 / Body, names in a list")],
    ["--text-sm", t("15 / Controls, second line")],
    ["--text-xs", t("14 / Room plates, quiet facts")],
    ["--text-2xs", t("13 / Badges, chart labels")],
    ["--text-3xs", t("12 / Keycaps, counts, smallest tags")],
  ]);
  const courses = [
    "Rekayasa Perangkat Lunak",
    "Probabilitas dan Statistika",
    "Jaringan Komputer",
    "Interaksi Manusia dan Komputer",
    "Basis Data Lanjut",
    "Kecerdasan Buatan",
    "Keamanan Informasi",
    "Bahasa Inggris",
  ];
  const codes: Record<string, MeetingStatus> = {
    H: "present",
    I: "excused",
    A: "absent",
    "-": "upcoming",
  };
  const semester = [..."HHHAHHIHHAH-----"].map((code, index) => ({
    number: index + 1,
    status: codes[code],
  }));
  const names = Object.keys(registry) as IconName[];
  $effect.pre(() => registerCourses(courses));

  let view = $state("week");
  let filter = $state("all");
  let classes = $state(true);
  let deadlines = $state(false);
  let query = $state("");
  let dialog = $state(false);
  let sheet = $state(false);
</script>

<svelte:head><title>{t("Design system · MIA++")}</title></svelte:head>

<div class="page">
  <header class="top">
    <Brand />
    <span class="title">{t("Design system")}</span>
    <AppearanceMenu />
  </header>

  <main>
    <section>
      <h2>{t("Surfaces and ink")}</h2>
      <p class="lead">
        {t(
          "Graphite neutrals separate the window, sidebar and raised surfaces by tone. One signal colour marks now, next and focus. Primary actions are set in ink.",
        )}
      </p>
      <div class="swatches">
        {#each [...surfaces, ...inks] as [token, label] (token)}
          <div class="swatch">
            <span class="chip" style:background={`var(${token})`}></span>
            <span class="name">{label}</span>
            <code>{token}</code>
          </div>
        {/each}
      </div>
    </section>

    <section>
      <h2>{t("Course lines")}</h2>
      <p class="lead">
        {t(
          "Each course keeps one hue and one code on every surface: bars, blocks, deadlines and attendance. Hues are assigned in name order, so up to twelve courses never share a colour.",
        )}
      </p>
      <div class="lines">
        {#each courses as course (course)}
          <div class="line-row course-tone" style={lineStyle(course)}>
            <CourseTag name={course} />
            <span class="block">{course}</span>
            <span class="pin"><Icon name="flag" weight="fill" size={16} /></span
            >
          </div>
        {/each}
      </div>
    </section>

    <section>
      <h2>{t("Type")}</h2>
      <p class="lead">
        {t(
          "Geist for everything, Geist Serif for page titles and the one item a page is about, Geist Mono for room codes and keys, tabular figures for times.",
        )}
      </p>
      <div class="type">
        {#each type as [token, label] (token)}
          <div class="type-row">
            <span
              class:serif={token === "--text-2xl" || token === "--text-xl"}
              style:font-size={`var(${token})`}
              >Rekayasa Perangkat Lunak 07:30</span
            >
            <code>{label}</code>
          </div>
        {/each}
      </div>
    </section>

    <section>
      <h2>{t("Icons")}</h2>
      <p class="lead">
        {t(
          "Phosphor only. Regular for controls, fill for the current place and live status, duotone for empty states, bold for the check mark. 20 beside text, 24 in navigation, 26 in front of a name.",
        )}
      </p>
      <div class="icons">
        {#each names as name (name)}
          <span class="glyph" title={name}><Icon {name} size={24} /></span>
        {/each}
      </div>
      <div class="weights">
        <span><Icon name="calendar-dots" size={28} /> {t("Regular")}</span>
        <span
          ><Icon name="calendar-dots" size={28} weight="fill" />
          {t("Fill")}</span
        >
        <span
          ><Icon name="calendar-dots" size={28} weight="duotone" />
          {t("Duotone")}</span
        >
        <span><Icon name="check" size={28} weight="bold" /> {t("Bold")}</span>
      </div>
    </section>

    <section>
      <h2>{t("Lists and panels")}</h2>
      <p class="lead">
        {t(
          "One frame, hairlines between, and two vertical lines: times, tags and icons stand on the first, names on the second.",
        )}
      </p>
      <div class="rows">
        <section>
          <h3 class="band">{t("Later today")}<span class="n num">2</span></h3>
          <ul>
            <li>
              <div class="row">
                <span class="row-lead"><CourseTag name={courses[0]} /></span>
                <span class="row-main">
                  <span class="row-title">{courses[0]}</span>
                  <span class="row-sub facts num">
                    <span>07:30–10:00</span>
                    <span><span class="plate small">IF-101</span></span>
                  </span>
                </span>
                <span class="row-end">{t("Today")}</span>
              </div>
            </li>
            <li>
              <div class="row">
                <span class="row-lead"><Icon name="article" size={26} /></span>
                <span class="row-main">
                  <span class="row-title">{courses[2]}</span>
                  <span class="row-sub">{t("Page")}</span>
                </span>
                <Icon name="caret-right" size={20} class="chev" />
              </div>
            </li>
          </ul>
        </section>
      </div>
      <p class="lead">
        {t(
          "A semester, meeting by meeting: filled in the course's colour once attended, grey when excused, hollow when missed, faint while still to come.",
        )}
      </p>
      <div class="panel semester">
        <MeetingMarks name={courses[2]} marks={semester} card />
        <MeetingKey name={courses[2]} />
        <MeetingMarks name={courses[2]} marks={semester} />
      </div>
    </section>

    <section>
      <h2>{t("Actions")}</h2>
      <div class="demo">
        <Button variant="primary">{t("Primary")}</Button>
        <Button>{t("Secondary")}</Button>
        <Button variant="ghost">{t("Ghost")}</Button>
        <Button variant="danger" icon="sign-out">{t("Log out")}</Button>
        <Button loading>{t("Loading")}</Button>
        <Button disabled>{t("Disabled")}</Button>
      </div>
      <div class="demo">
        <Button size="sm" icon="arrows-clockwise">{t("Small")}</Button>
        <Button size="lg" variant="primary" iconRight="arrow-right"
          >{t("Large")}</Button
        >
        <IconButton
          icon="sidebar-simple"
          label={t("Collapse sidebar")}
          keys={["["]}
        />
        <IconButton
          icon="magnifying-glass"
          label={t("Search")}
          keys={["Ctrl", "K"]}
        />
        <Kbd keys={["G", "T"]} />
        <Spinner />
      </div>
    </section>

    <section>
      <h2>{t("Selection and filters")}</h2>
      <div class="demo">
        <Segmented
          bind:value={view}
          label={t("View")}
          options={[
            { value: "timeline", label: "Timeline" },
            { value: "week", label: "Week" },
            { value: "month", label: "Month" },
          ]}
        />
        <ToggleChip bind:pressed={classes}>{t("Classes")}</ToggleChip>
        <ToggleChip bind:pressed={deadlines}>{t("Deadlines")}</ToggleChip>
      </div>
      <div class="demo">
        <Segmented
          bind:value={filter}
          variant="tabs"
          label={t("Filter")}
          options={[
            { value: "all", label: "All", count: 12 },
            { value: "upcoming", label: "Upcoming", count: 5 },
            { value: "past", label: "Passed", count: 7 },
          ]}
        />
        <div style="width: 16rem">
          <SearchField
            bind:value={query}
            label={t("Filter")}
            placeholder={t("Filter assignments")}
            shortcut="/"
          />
        </div>
      </div>
    </section>

    <section>
      <h2>{t("Status")}</h2>
      <div class="demo">
        <Badge>{t("Neutral")}</Badge>
        <Badge tone="accent">{t("Due in 3 h")}</Badge>
        <Badge tone="success" icon="seal-check">{t("Approved")}</Badge>
        <Badge tone="warning">{t("Not started")}</Badge>
        <Badge tone="danger">{t("Needs revision")}</Badge>
      </div>
      <div class="stack">
        <Notice tone="warning">
          {t("{service} needs to reconnect before this page can update.", {
            service: "Classroom",
          })}
          {#snippet action()}<Button size="sm" icon="arrows-clockwise"
              >{t("Reconnect")}</Button
            >{/snippet}
        </Notice>
        <Notice tone="neutral"
          >{t(
            "Your regular MIA timetable is placed on the current week only.",
          )}</Notice
        >
        <Meter
          value={108}
          max={144}
          label={t("SKS earned")}
          valueText="108 of 144 SKS"
        />
        <div class="skeleton-demo">
          <span class="skeleton" style="width: 40%; height: 1rem"></span>
          <span class="skeleton" style="width: 70%; height: 1rem"></span>
        </div>
      </div>
      <div class="empty-frame">
        <EmptyState icon="calendar-check" title={t("Nothing due")}>
          {t("No upcoming Classroom deadlines in the next six weeks.")}
        </EmptyState>
      </div>
    </section>

    <section>
      <h2>{t("Overlays")}</h2>
      <div class="demo">
        <Button onclick={() => (dialog = true)}>{t("Open dialog")}</Button>
        <Button onclick={() => (sheet = true)}>{t("Open sheet")}</Button>
        <Button onclick={() => toast.success("Data refreshed.")}
          >{t("Show toast")}</Button
        >
        <Button
          onclick={() =>
            toast.error("Could not open the link in your browser.", {
              description:
                "Check that a default browser is set, then try again.",
            })}>{t("Show error toast")}</Button
        >
      </div>
    </section>
  </main>
</div>

<Dialog
  bind:open={dialog}
  title={t("Log out of MIA++?")}
  description={t("This ends your myITS session on this device.")}
>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (dialog = false)}
      >{t("Cancel")}</Button
    >
    <Button variant="danger" onclick={() => (dialog = false)}
      >{t("Log out")}</Button
    >
  {/snippet}
</Dialog>

<Sheet bind:open={sheet} title="Probabilitas dan Statistika">
  {#snippet header()}<CourseTag name="Probabilitas dan Statistika" />
    {t("Class")}{/snippet}
  <p class="lead">{t("A sheet peeks at one item without leaving the page.")}</p>
</Sheet>

<style>
  .page {
    min-height: 100dvh;
  }
  .top {
    position: sticky;
    top: 0;
    z-index: 10;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: var(--topbar-height);
    padding: 0 var(--page-gutter);
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }
  .title {
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .top :global(:last-child) {
    margin-inline-start: auto;
  }
  main {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-10);
    max-width: 64rem;
    margin-inline: auto;
    padding: var(--space-8) var(--page-gutter) var(--space-12);
  }
  main > section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }
  h2 {
    margin: 0;
    font-size: var(--text-md);
  }
  .lead {
    max-width: 65ch;
    margin: calc(var(--space-2) * -1) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .swatches {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    gap: var(--space-3);
  }
  .swatch {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-xs);
  }
  .chip {
    height: 3rem;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }
  .name {
    font-weight: 500;
  }
  code {
    flex: none;
    color: var(--fg-muted);
    font-size: var(--text-2xs);
  }
  .lines {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
    gap: var(--space-2);
  }
  .line-row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .block {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: var(--space-1-5) var(--space-2);
    border: 1px solid var(--course-edge);
    border-radius: var(--radius-sm);
    background: var(--course-fill);
    color: var(--course-ink);
    font-size: var(--text-xs);
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pin {
    display: grid;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
    border: 1px solid var(--course-edge);
    border-radius: 50%;
    color: var(--course-ink);
  }
  .type {
    display: grid;
    border-top: 1px solid var(--line);
  }
  .type-row {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-1) var(--space-4);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--line);
  }
  .type-row span {
    font-weight: 500;
    line-height: 1.25;
  }
  .type-row .serif {
    font-family: var(--font-display);
    font-weight: 400;
    letter-spacing: -0.015em;
  }
  .icons {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(2.5rem, 1fr));
    gap: var(--space-1);
  }
  .glyph {
    display: grid;
    place-items: center;
    height: 2.5rem;
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
  }
  .glyph:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .weights,
  .semester {
    display: grid;
    justify-items: start;
    gap: var(--space-5);
  }
  .semester > :global(.card) {
    width: 100%;
  }
  .demo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }
  .weights span {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }
  .stack {
    display: grid;
    gap: var(--space-3);
    max-width: 40rem;
  }
  .skeleton-demo {
    display: grid;
    gap: var(--space-2);
  }
  .empty-frame {
    max-width: 40rem;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
</style>
