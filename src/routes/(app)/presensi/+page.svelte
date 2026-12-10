<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { t } from "$lib/i18n/locale.svelte";
  import { MediaQuery } from "svelte/reactivity";
  import CourseListItem from "$lib/components/course/CourseListItem.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { isTyping } from "$lib/workspace/keys";
  import { sampleAttendance } from "$lib/workspace/data";
  import AttendanceDetail from "$lib/workspace/presensi/AttendanceDetail.svelte";
  import {
    attendanceMinimum,
    attendedShare,
    riskLabels,
  } from "$lib/workspace/presensi/presensi";
  import { courseKey } from "$lib/components/course/courses.svelte";
  import { lecturerName } from "$lib/workspace/data";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  const ws = getWorkspace();
  const wide = new MediaQuery("(min-width: 64rem)");
  const historyUrl = "https://mia.its.ac.id/presensi/riwayat";

  $effect(() => ws.ensureAttendance());

  const courses = $derived(
    ws.demo ? sampleAttendance : ws.attendance.data?.courses,
  );
  let chosen = $state<string | undefined>();
  // A link to one course (Today, the command menu) opens it, also when
  // Presensi is already showing.
  $effect(() => {
    const course = page.url.searchParams.get("course");
    if (course) chosen = course;
  });
  const selectedId = $derived(
    chosen ??
      (wide.current && courses?.length
        ? String(courses[0].id_kelas)
        : undefined),
  );
  const selectedCourse = $derived(
    courses?.find((course) => String(course.id_kelas) === selectedId),
  );
  /** On compact screens, `?course=` drives a dedicated detail page instead
   *  of expanding an inline accordion inside the course list. */
  const mobileCourseId = $derived(
    !wide.current
      ? (page.url.searchParams.get("course") ?? undefined)
      : undefined,
  );
  const mobileCourse = $derived(
    mobileCourseId
      ? courses?.find((course) => String(course.id_kelas) === mobileCourseId)
      : undefined,
  );
  const mobileClassUrl = $derived(
    mobileCourse
      ? `https://mia.its.ac.id/presensi/detail?id_kelas=${encodeURIComponent(String(mobileCourse.id_kelas))}&is_riwayat=1`
      : undefined,
  );
  const loading = $derived(
    !ws.demo &&
      !courses &&
      (ws.attendance.loading || ws.miaState === "checking" || !ws.miaState),
  );

  const risks = $derived(
    new Map(
      ws.attendanceRisks.map((item) => [
        String(item.course.id_kelas),
        item.risk,
      ]),
    ),
  );

  /** Lecturers by course name, from the MIA timetable. */
  const lecturers = $derived(
    new Map(
      (ws.courses ?? []).map((course) => [
        courseKey(course.nama_mk),
        (course.pengajar ?? []).map(lecturerName).filter(Boolean),
      ]),
    ),
  );

  function select(id: string) {
    chosen = id;
    if (!wide.current) {
      void goto(`/presensi?course=${encodeURIComponent(id)}`);
    } else if (window.scrollY > 0) {
      window.scrollTo({ top: 0, behavior: "instant" });
    }
  }

  function backToList() {
    void goto("/presensi");
  }

  function onkeydown(event: KeyboardEvent) {
    if (
      event.key === "Escape" &&
      !wide.current &&
      mobileCourse &&
      !isTyping(event) &&
      !ws.commandOpen &&
      !ws.sheetOpen &&
      !ws.shortcutsOpen &&
      !ws.logoutOpen &&
      !ws.checkInOpen
    ) {
      event.preventDefault();
      backToList();
    }
  }
</script>

<svelte:window {onkeydown} />

{#if !wide.current && mobileCourse}
  {@const display = ws.attendanceName(mobileCourse)}
  <div class="subpage swap">
    <header class="sub-topbar">
      <button type="button" class="back" onclick={backToList}>
        <Icon name="arrow-left" size={16} class="nudge-back" />
        <span>{t("Presensi")}</span>
      </button>
      <div class="sub-actions">
        {#if !ws.demo && mobileClassUrl}
          <a
            class="ext"
            href={mobileClassUrl}
            target="_blank"
            rel="noopener noreferrer"
            onclick={(event) => ws.openExternal(event, mobileClassUrl)}
            >{t("Open class in MIA")}
            <Icon name="arrow-square-out" size={14} /></a
          >
        {:else if ws.demo}
          <Badge icon="info">{t("Sample data")}</Badge>
        {/if}
      </div>
    </header>

    <div class="frame">
      <div class="content">
        <SyncNotices services={["attendance"]} />
        <section class="pane" aria-labelledby="subpage-title">
          <header class="pane-head">
            <CourseTag name={mobileCourse.nama_mk} />
            <div>
              <h1 id="subpage-title">{display.title}</h1>
              {#if display.code || mobileCourse.is_wajib_presensi === false}
                <p>
                  {[
                    display.code,
                    mobileCourse.is_wajib_presensi === false
                      ? t("Attendance optional")
                      : undefined,
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </p>
              {/if}
              {#if lecturers.get(courseKey(mobileCourse.nama_mk))?.length}
                <p class="lecturers">
                  {lecturers.get(courseKey(mobileCourse.nama_mk))?.join(" · ")}
                </p>
              {/if}
            </div>
          </header>
          <div class="pane-body">
            <AttendanceDetail course={mobileCourse} />
          </div>
        </section>
      </div>
    </div>
  </div>
{:else}
  <PageHeader title={t("Presensi")}>
    {#snippet actions()}
      <a class="ext schedule-link" href="/schedule"
        ><Icon name="calendar-dots" size={14} /> {t("Schedule")}</a
      >
      {#if ws.demo}
        <Badge icon="info">{t("Sample data")}</Badge>
      {:else}
        <a
          class="ext"
          href={historyUrl}
          target="_blank"
          rel="noopener noreferrer"
          onclick={(event) => ws.openExternal(event, historyUrl)}
          >{t("Open in MIA")}
          <Icon name="arrow-square-out" size={14} /></a
        >
      {/if}
    {/snippet}
  </PageHeader>

  <div class="frame">
    <div class="content">
      <SyncNotices services={["attendance"]} />

      <div class="master" class:has-detail={wide.current && !!selectedCourse}>
        <section class="courses" aria-labelledby="courses-title">
          <div class="courses-head">
            <h2 id="courses-title" class="section-title">
              {t("Courses")}{#if courses}<span class="n num"
                  >{courses.length}</span
                >{/if}
            </h2>
            <p class="rule">
              {t("{minimum}% minimum · Excused & sick count", {
                minimum: attendanceMinimum,
              })}
            </p>
          </div>
          {#if loading}
            <div
              class="skeletons"
              role="status"
              aria-label={t("Loading courses")}
            >
              {#each [72, 58, 66, 50] as width (width)}
                <div class="skeleton-row">
                  <span
                    class="skeleton"
                    style="width: 2.25rem; height: 1.125rem"
                  ></span>
                  <span class="skeleton" style="width: {width}%; height: 1rem"
                  ></span>
                </div>
              {/each}
            </div>
          {:else if !courses}
            <EmptyState
              icon="user-check"
              title={t("Attendance is unavailable")}
              compact
              level={3}
            >
              {ws.miaState === "failed"
                ? t("Reconnect MIA to load your courses.")
                : t("MIA did not return your courses.")}
              {#snippet action()}
                {#if ws.miaState === "connected"}
                  <Button
                    size="sm"
                    variant="secondary"
                    icon="arrows-clockwise"
                    loading={ws.attendance.loading}
                    onclick={() => ws.loadAttendance()}>{t("Try again")}</Button
                  >
                {/if}
              {/snippet}
            </EmptyState>
          {:else if !courses.length}
            <EmptyState
              icon="user-check"
              title={t("No courses this semester")}
              compact
              level={3}
            >
              {t("MIA returned no classes for the current semester.")}
            </EmptyState>
          {:else}
            <ul>
              {#each courses as course, index (course.id_kelas)}
                {@const id = String(course.id_kelas)}
                {@const active = wide.current && selectedId === id}
                {@const detail = ws.attendanceDetail(id)}
                {@const share = detail?.stats
                  ? attendedShare(detail.stats)
                  : undefined}
                {@const risk = risks.get(id)}
                {@const display = ws.attendanceName(course)}
                <li class="enter" style:--i={index}>
                  <CourseListItem
                    name={course.nama_mk}
                    title={display.title}
                    {active}
                    onclick={() => select(id)}
                  >
                    {#snippet sub()}
                      {@const meta = [
                        display.code,
                        course.is_wajib_presensi === false
                          ? t("Attendance optional")
                          : undefined,
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                      {#if meta}<span>{meta}</span
                        >{/if}{#if risk && risk.state !== "safe"}<Badge
                          tone={risk.state === "watch" ? "warning" : "danger"}
                          size="sm"
                          dot>{t(riskLabels[risk.state])}</Badge
                        >{/if}
                    {/snippet}
                    {#snippet trail()}
                      {#if share?.rate != null}
                        <span class="pct num"
                          >{share.rate}%<span class="sr-only">
                            {t("attended")}</span
                          ></span
                        >
                      {/if}
                    {/snippet}
                  </CourseListItem>
                </li>
              {/each}
            </ul>
          {/if}
        </section>

        {#if wide.current && selectedCourse}
          {@const display = ws.attendanceName(selectedCourse)}
          <section class="pane" aria-labelledby="pane-title">
            <header class="pane-head">
              <CourseTag name={selectedCourse.nama_mk} />
              <div>
                <h2 id="pane-title">{display.title}</h2>
                {#if display.code || selectedCourse.is_wajib_presensi === false}
                  <p>
                    {[
                      display.code,
                      selectedCourse.is_wajib_presensi === false
                        ? t("Attendance optional")
                        : undefined,
                    ]
                      .filter(Boolean)
                      .join(" · ")}
                  </p>
                {/if}
                {#if lecturers.get(courseKey(selectedCourse.nama_mk))?.length}
                  <p class="lecturers">
                    {lecturers
                      .get(courseKey(selectedCourse.nama_mk))
                      ?.join(" · ")}
                  </p>
                {/if}
              </div>
            </header>
            <div class="pane-body">
              <AttendanceDetail course={selectedCourse} />
            </div>
          </section>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .lecturers {
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .rule {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    margin: 0 0 var(--space-3);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .ext {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0 var(--space-2);
    height: 1.75rem;
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  /* Phones reach Schedule from the tab bar; the title keeps the room. */
  @media (max-width: 40rem) {
    .schedule-link {
      display: none;
    }
  }
  .ext:hover {
    background: var(--hover);
    color: var(--fg);
  }
  /* Follows the width it has: with room, the courses become a column on
     the left with the selected course beside them. */
  .content {
    display: grid;
    gap: var(--space-4);
    max-width: 128rem;
    padding: var(--space-4) var(--page-gutter) 0;
  }
  .master {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
    gap: var(--space-6) var(--space-5);
  }
  /* The heading block takes the first row; the list and the selected
     course both start on the second, so their tops always line up. */
  .master.has-detail {
    grid-template-columns: minmax(18rem, 0.9fr) minmax(0, 1.1fr);
    grid-template-rows: auto auto;
    row-gap: 0;
  }
  .master.has-detail .courses {
    display: grid;
    grid-row: 1 / span 2;
    grid-template-rows: subgrid;
    align-items: start;
  }
  .master.has-detail .courses > ul {
    position: sticky;
    top: calc(var(--header-height) + var(--space-4));
    max-height: calc(100dvh - var(--header-height) - var(--space-8));
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .master.has-detail .pane {
    grid-row: 2;
    grid-column: 2;
  }
  @media (min-width: 76rem) {
    .master.has-detail {
      grid-template-columns: minmax(20rem, 27rem) minmax(0, 1fr);
      column-gap: var(--space-8);
    }
  }
  .section-title {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    margin: 0 0 var(--space-2);
    font-size: var(--text-sm);
    font-weight: 600;
  }
  .n {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .courses ul,
  .skeletons {
    margin: 0;
    padding: var(--space-1);
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .skeleton-row {
    display: flex;
    gap: var(--space-3);
    padding: var(--space-3);
  }
  .pct {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
  }
  .subpage {
    display: flex;
    flex-direction: column;
    min-height: 100%;
  }
  .sub-topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--header-height);
    padding: 0 var(--page-gutter);
    background: color-mix(
      in oklch,
      var(--bg) var(--bar-fill, 92%),
      transparent
    );
    -webkit-backdrop-filter: var(--bar-blur);
    backdrop-filter: var(--bar-blur);
    border-bottom: 1px solid var(--line);
  }
  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1-5);
    min-height: 2.25rem;
    padding: 0 var(--space-2);
    margin-inline-start: calc(var(--space-2) * -1);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: var(--text-sm);
    font-weight: 500;
    cursor: pointer;
    transition:
      color var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out);
  }
  .back:hover {
    color: var(--fg);
    background: var(--hover);
  }
  .sub-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .swap {
    animation: overlay-in var(--dur-2) var(--ease-out) both;
  }
  .pane {
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  .pane-head {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5);
    border-bottom: 1px solid var(--line);
  }
  .pane-head :global(.tag) {
    margin-top: 0.3125rem;
  }
  .pane-head h1,
  .pane-head h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.01em;
  }
  .pane-head p {
    margin: var(--space-0-5) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .pane-body {
    padding: var(--space-5);
  }
  @media (max-width: 47.99rem) {
    .sub-topbar {
      top: calc(3rem + env(safe-area-inset-top));
      min-height: 2.75rem;
    }
    .pane-head,
    .pane-body {
      padding: var(--space-4);
    }
  }
  @media (pointer: coarse) {
    .back {
      min-height: var(--target-touch);
    }
  }
</style>
