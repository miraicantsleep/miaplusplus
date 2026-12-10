<script lang="ts">
  import { goto } from "$app/navigation";
  import { invoke } from "@tauri-apps/api/core";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { android } from "$lib/platform";
  import { toast } from "svelte-sonner";
  import { errorMessage } from "$lib/errors";
  import { locale, serviceMessage, t } from "$lib/i18n/locale.svelte";
  import { page } from "$app/state";
  import { MediaQuery } from "svelte/reactivity";
  import CourseListItem from "$lib/components/course/CourseListItem.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import SearchField from "$lib/components/ui/SearchField.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import { isTyping } from "$lib/workspace/keys";
  import {
    changedLabel,
    filterMaterials,
    isRecent,
    lastChange,
    latestBuckets,
    latestRows,
    materialCount,
    materialLook,
    materialRows,
    orderedSections,
    rowUpdatedAt,
    sampleMaterials,
    type CourseMaterials,
    type LatestBucket,
    type Material,
    type MaterialRow,
    type MaterialSection,
    type MaterialSort,
  } from "$lib/workspace/materials/materials";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import SyncNotices from "$lib/workspace/shell/SyncNotices.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  const ws = getWorkspace();
  /** The same width as Presensi, where a detail pane sits beside the list. */
  const wide = new MediaQuery("(min-width: 64rem)");
  $effect(() => ws.ensureMaterials());

  type Selection = "latest" | number;
  const selectionKey = "miaplusplus.materials.selection";
  const orderKey = "miaplusplus.materials.order";
  function savedSelection(): Selection | undefined {
    try {
      const raw = localStorage.getItem(selectionKey);
      if (raw === "latest") return "latest";
      const id = raw ? Number(raw) : NaN;
      return Number.isFinite(id) ? id : undefined;
    } catch {
      return undefined;
    }
  }
  function savedOrder(): MaterialSort {
    try {
      return localStorage.getItem(orderKey) === "newest" ? "newest" : "oldest";
    } catch {
      return "oldest";
    }
  }
  /** On a phone, nothing is open until a course is tapped (as Presensi). */
  let chosen = $state<Selection | null | undefined>(savedSelection());
  let courseOrder = $state<MaterialSort>(savedOrder());
  const sortOptions = $derived([
    { value: "oldest" as const, label: t("Oldest") },
    { value: "newest" as const, label: t("Newest") },
  ]);
  function setCourseOrder(next: MaterialSort) {
    courseOrder = next;
    try {
      localStorage.setItem(orderKey, next);
    } catch {
      // Optional preference only.
    }
  }
  let query = $state("");
  let search = $state<HTMLInputElement>();
  let downloadingId = $state<number | null>(null);

  type DownloadedMaterial = { path: string; filename: string; bytes: number };

  async function openMaterial(
    event: MouseEvent,
    material: Material,
    course: CourseMaterials | null,
  ) {
    if (material.kind === "page" && (material.url || ws.demo)) {
      event.preventDefault();
      const cid = course?.id ?? selectedCourse?.id;
      const params = new URLSearchParams({ id: String(material.id) });
      if (cid !== undefined) params.set("course", String(cid));
      void goto(`/materials/read?${params.toString()}`);
      return;
    }
    if (!material.url) return;
    if (material.kind === "file" && ws.auth.native && !ws.demo) {
      event.preventDefault();
      if (downloadingId === material.id) return;
      downloadingId = material.id;
      try {
        const saved = await invoke<DownloadedMaterial>(
          "classroom_download_material",
          { url: material.url, suggestedName: material.name },
        );
        toast.success(t("Saved {file}", { file: saved.filename }), {
          description: t("Saved to Downloads."),
          // On Android the path is a Downloads entry, opened in another app.
          action: android
            ? {
                label: t("Open"),
                onClick: () =>
                  void invoke("android_open_download", {
                    uri: saved.path,
                  }).catch((err) =>
                    toast.error(
                      errorMessage(err, "This file cannot be opened."),
                    ),
                  ),
              }
            : {
                label: t("Show in folder"),
                onClick: () => void revealItemInDir(saved.path).catch(() => {}),
              },
        });
      } catch (err) {
        toast.error(
          errorMessage(err, "Could not download file. Open it in Classroom."),
          {
            action: {
              label: t("Open in Classroom"),
              onClick: () => ws.openExternal(null, material.url),
            },
          },
        );
      } finally {
        if (downloadingId === material.id) downloadingId = null;
      }
      return;
    }
    ws.openExternal(event, material.url);
  }

  // A link to one course (a class's sheet, the command menu) opens it.
  $effect(() => {
    const view = page.url.searchParams.get("view");
    if (view === "latest") {
      chosen = "latest";
      return;
    }
    const id = Number(page.url.searchParams.get("course") ?? NaN);
    if (Number.isFinite(id)) chosen = id;
  });

  function select(next: Selection) {
    chosen = next;
    try {
      localStorage.setItem(selectionKey, String(next));
    } catch {
      // Only a convenience; the first course is a fine default.
    }
    if (!wide.current) {
      const dest =
        next === "latest"
          ? "/materials?view=latest"
          : `/materials?course=${next}`;
      void goto(dest);
    } else if (window.scrollY > 0) {
      window.scrollTo({ top: 0, behavior: "instant" });
    }
  }

  function backToList() {
    void goto("/materials");
  }

  const data = $derived(ws.demo ? sampleMaterials() : ws.materials.data);
  const courseName = (course: CourseMaterials) => ws.classroomName(course.name);
  const courses = $derived(data?.courses ?? []);
  /** Courses with something posted, in Classroom's order. */
  const posted = $derived(courses.filter((course) => course.sections.length));
  /** Courses whose lecturers have posted nothing yet. */
  const empty = $derived(courses.filter((course) => !course.sections.length));

  /** The open course or Latest; beside the list, never nothing. */
  const selected = $derived.by((): Selection | null => {
    if (chosen === null)
      return wide.current ? (posted[0]?.id ?? "latest") : null;
    if (chosen === "latest") return "latest";
    if (chosen !== undefined && courses.some((course) => course.id === chosen))
      return chosen;
    return wide.current ? (posted[0]?.id ?? "latest") : null;
  });
  const selectedCourse = $derived(
    typeof selected === "number"
      ? courses.find((course) => course.id === selected)
      : undefined,
  );
  /** On compact screens, the URL query drives the full-page course view so
   *  Back returns cleanly to the list instead of expanding an inline accordion. */
  const mobileSelection = $derived.by((): Selection | null => {
    if (wide.current) return null;
    if (page.url.searchParams.get("view") === "latest") return "latest";
    const id = Number(page.url.searchParams.get("course") ?? NaN);
    if (Number.isFinite(id) && courses.some((course) => course.id === id))
      return id;
    return null;
  });
  const mobileCourse = $derived(
    typeof mobileSelection === "number"
      ? courses.find((course) => course.id === mobileSelection)
      : undefined,
  );

  const searching = $derived(query.trim().length > 0);
  const matches = $derived(filterMaterials(posted, query, courseName));
  const matchTotal = $derived(
    matches.reduce((n, course) => n + materialCount(course), 0),
  );
  const latest = $derived(latestBuckets(latestRows(posted), ws.today));
  const total = $derived(posted.reduce((n, c) => n + materialCount(c), 0));
  const newest = $derived(lastChange(posted));
  const loading = $derived(
    !ws.demo && !data && !ws.materials.error && ws.classroomState !== "failed",
  );

  const when = (seconds: number) =>
    changedLabel(seconds, ws.today, locale.language);
  const exact = (seconds: number) =>
    new Intl.DateTimeFormat(locale.language === "id" ? "id-ID" : "en-GB", {
      timeZone: "Asia/Jakarta",
      weekday: "long",
      day: "numeric",
      month: "long",
      year: "numeric",
      hour: "2-digit",
      minute: "2-digit",
      hourCycle: "h23",
    }).format(seconds * 1000);

  function summary(count: number, changed: number | null) {
    return changed === null
      ? t(count === 1 ? "{count} item" : "{count} items", { count })
      : t(count === 1 ? "{count} item · {date}" : "{count} items · {date}", {
          count,
          date: when(changed),
        });
  }

  function bucketTitle(bucket: LatestBucket) {
    if (bucket.id === "recent") return t("Last 7 days");
    if (bucket.id === "earlier") return t("Earlier");
    // Undated means "saved before the course began" only where Classroom
    // gave that course's times.
    return bucket.items.every(({ course }) => course.dated)
      ? t("Before this semester")
      : t("No date");
  }

  /** A section named after its only material says nothing new. */
  function sectionHeading(section: MaterialSection) {
    const title = section.title.trim().toLowerCase();
    return (
      !!title &&
      !(
        section.materials.length === 1 &&
        section.materials[0].name.trim().toLowerCase() === title
      )
    );
  }

  const rowKey = (row: MaterialRow) =>
    row.kind === "set" ? `set-${row.variants[0].material.id}` : row.material.id;

  function onkeydown(event: KeyboardEvent) {
    if (
      event.key === "Escape" &&
      !wide.current &&
      mobileSelection !== null &&
      !isTyping(event) &&
      !ws.commandOpen &&
      !ws.sheetOpen &&
      !ws.shortcutsOpen &&
      !ws.logoutOpen &&
      !ws.checkInOpen
    ) {
      event.preventDefault();
      backToList();
      return;
    }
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
</script>

<svelte:window {onkeydown} />

<!-- One material, or a set of variants, with where it sits and when it changed. -->
{#snippet item(
  row: MaterialRow,
  course: CourseMaterials | null,
  place: string | null,
)}
  {@const first = row.kind === "set" ? row.variants[0].material : row.material}
  {@const look = materialLook(first)}
  {@const updated = rowUpdatedAt(row)}
  {@const canOpenSingle =
    row.kind === "single" &&
    (!!row.material.url || (ws.demo && row.material.kind === "page"))}
  {@const actionIcon =
    row.kind === "single"
      ? row.material.kind === "page"
        ? "arrow-right"
        : row.material.kind === "file" && ws.auth.native && !ws.demo
          ? "download-simple"
          : "arrow-square-out"
      : null}
  {#snippet inside()}
    <span class="glyph" title={t(look.label)}
      ><Icon name={look.icon} size={16} /></span
    >
    <span class="what">
      <span class="name"
        >{row.kind === "set" ? row.name : row.material.name}</span
      >
      {#if row.kind === "set"}
        <span class="variants">
          {#if row.label}<span class="variant-label">{row.label}</span>{/if}
          {#each row.variants as variant (variant.material.id)}
            {#if variant.material.url || (ws.demo && variant.material.kind === "page")}
              <a
                class="variant num"
                href={variant.material.kind === "page"
                  ? `/materials/read?course=${course?.id ?? selectedCourse?.id ?? ""}&id=${variant.material.id}`
                  : variant.material.url}
                target={variant.material.kind === "page" ? undefined : "_blank"}
                rel={variant.material.kind === "page"
                  ? undefined
                  : "noopener noreferrer"}
                onclick={(event) =>
                  void openMaterial(
                    event,
                    variant.material,
                    course ?? selectedCourse ?? null,
                  )}>{variant.text}</a
              >
            {:else}
              <span class="variant num">{variant.text}</span>
            {/if}
          {/each}
        </span>
      {/if}
      {#if course || place}
        <span class="sub facts">
          {#if course}<span class="fact-course"
              ><CourseTag name={course.name} size="sm" />{courseName(
                course,
              )}</span
            >{/if}
          {#if place}<span class="part">{place}</span>{/if}
        </span>
      {/if}
    </span>
    <span class="trail-col">
      {#if updated !== null}
        <time
          class="when num"
          class:recent={isRecent(updated, ws.today)}
          datetime={new Date(updated * 1000).toISOString()}
          title={t("Last changed {date}", { date: exact(updated) })}
          >{when(updated)}</time
        >
      {/if}
      {#if row.kind === "single" && downloadingId === row.material.id}
        <span class="cue busy" aria-hidden="true"><Spinner size={14} /></span>
      {:else if canOpenSingle && actionIcon}
        <span class="cue" aria-hidden="true"
          ><Icon
            name={actionIcon}
            size={14}
            class={actionIcon === "arrow-right" ? "nudge" : ""}
          /></span
        >
      {:else}
        <span class="cue" aria-hidden="true"></span>
      {/if}
    </span>
  {/snippet}
  {#if canOpenSingle && row.kind === "single"}
    {@const single = row.material}
    <a
      class="item"
      class:downloading={downloadingId === single.id}
      href={single.kind === "page"
        ? `/materials/read?course=${course?.id ?? selectedCourse?.id ?? ""}&id=${single.id}`
        : single.url}
      target={single.kind === "page" ? undefined : "_blank"}
      rel={single.kind === "page" ? undefined : "noopener noreferrer"}
      onclick={(event) =>
        void openMaterial(event, single, course ?? selectedCourse ?? null)}
    >
      {@render inside()}
    </a>
  {:else}
    <div class="item" class:set={row.kind === "set"}>{@render inside()}</div>
  {/if}
{/snippet}

<!-- What a selection shows: a course's sections, or every course newest first. -->
{#snippet body(selection: Selection)}
  {#if selection === "latest"}
    {#each latest as bucket (bucket.id)}
      <section class="group" aria-labelledby="bucket-{bucket.id}">
        <h3 id="bucket-{bucket.id}" class="band">
          {bucketTitle(bucket)}<span class="n num"
            >{bucket.items.reduce(
              (sum, { row }) =>
                sum + (row.kind === "set" ? row.variants.length : 1),
              0,
            )}</span
          >
        </h3>
        <ul class="items">
          {#each bucket.items as { course, section, row } (`${course.id}-${rowKey(row)}`)}
            <li>
              {@render item(
                row,
                course,
                sectionHeading(section) ? section.title : null,
              )}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {:else}
    {@const course = courses.find((entry) => entry.id === selection)}
    {#if course && !course.sections.length}
      <EmptyState
        icon="books"
        title={t("Nothing posted yet")}
        compact
        level={3}
      />
    {:else if course}
      {#each orderedSections(course.sections, courseOrder) as { section, rows }, index (index)}
        <section class="group">
          {#if sectionHeading(section)}
            <h3 class="band">
              {section.title}<span class="n num"
                >{section.materials.length}</span
              >
            </h3>
          {/if}
          <ul class="items">
            {#each rows as row (rowKey(row))}
              <li>{@render item(row, null, null)}</li>
            {/each}
          </ul>
        </section>
      {/each}
    {/if}
  {/if}
{/snippet}

{#snippet results()}
  {#if !matches.length}
    <EmptyState
      icon="magnifying-glass"
      title={t("No materials match")}
      compact
      level={3}
    >
      {t("Nothing matches “{query}”.", { query: query.trim() })}
      {#snippet action()}
        <Button size="sm" variant="secondary" onclick={() => (query = "")}
          >{t("Clear filters")}</Button
        >
      {/snippet}
    </EmptyState>
  {:else}
    {#each matches as course (course.id)}
      <section class="group" aria-labelledby="match-{course.id}">
        <h3 id="match-{course.id}" class="band">
          <CourseTag name={course.name} size="sm" />
          {courseName(course)}<span class="n num">{materialCount(course)}</span>
        </h3>
        <ul class="items">
          {#each course.sections as section, index (index)}
            {#each materialRows(section.materials) as row (rowKey(row))}
              <li>
                {@render item(
                  row,
                  null,
                  sectionHeading(section) ? section.title : null,
                )}
              </li>
            {/each}
          {/each}
        </ul>
      </section>
    {/each}
  {/if}
{/snippet}

{#if !wide.current && mobileSelection !== null && posted.length}
  <div class="subpage swap">
    <header class="sub-topbar">
      <button type="button" class="back" onclick={backToList}>
        <Icon name="arrow-left" size={16} class="nudge-back" />
        <span>{t("Materials")}</span>
      </button>
      <div class="sub-actions">
        {#if mobileCourse?.url}
          <a
            class="ext"
            href={mobileCourse.url}
            target="_blank"
            rel="noopener noreferrer"
            onclick={(event) => ws.openExternal(event, mobileCourse.url)}
            >{t("Open in Classroom")}
            <Icon name="arrow-square-out" size={14} /></a
          >
        {:else if ws.demo}
          <Badge icon="info">{t("Sample data")}</Badge>
        {/if}
      </div>
    </header>

    <div class="frame">
      <div class="content">
        {#if ws.classroomState === "failed"}
          <SyncNotices services={["classroom"]} />
        {:else if ws.materials.error && data}
          <div class="problem" role="status">
            <Icon name="warning-circle" size={14} />
            <span>{serviceMessage(ws.materials.error)}</span>
            <Button
              size="sm"
              variant="ghost"
              icon="arrows-clockwise"
              loading={ws.materials.loading}
              onclick={() => ws.materials.load()}>{t("Try again")}</Button
            >
          </div>
        {/if}

        <section class="pane" aria-labelledby="subpage-title">
          <header
            class="pane-head"
            class:plain-head={mobileSelection === "latest"}
          >
            {#if mobileSelection === "latest"}
              <span class="head-icon" aria-hidden="true"
                ><Icon name="clock" size={18} /></span
              >
              <div class="head-text">
                <h1 id="subpage-title" class="plain">{t("Latest")}</h1>
                <p>{t("Newest first")}</p>
              </div>
            {:else if mobileCourse}
              <CourseTag name={mobileCourse.name} />
              <div class="head-text">
                <h1 id="subpage-title">{courseName(mobileCourse)}</h1>
                {#if mobileCourse.sections.length}
                  <p class="num">
                    {summary(
                      materialCount(mobileCourse),
                      lastChange([mobileCourse]),
                    )}
                  </p>
                {/if}
              </div>
              {#if mobileCourse.sections.length}
                <div class="pane-actions">
                  <Segmented
                    value={courseOrder}
                    onchange={setCourseOrder}
                    options={sortOptions}
                    label={t("Sort materials")}
                    size="sm"
                  />
                </div>
              {/if}
            {/if}
          </header>
          <div class="pane-body">
            {@render body(mobileSelection)}
          </div>
        </section>
      </div>
    </div>
  </div>
{:else}
  <PageHeader title={t("Materials")}>
    {#snippet context()}
      {#if posted.length}<span class="num">{summary(total, newest)}</span>{/if}
    {/snippet}
    {#snippet actions()}
      {#if ws.demo}<Badge icon="info">{t("Sample data")}</Badge>{/if}
    {/snippet}
  </PageHeader>

  <div class="frame">
    <div class="content">
      {#if ws.classroomState === "failed"}
        <SyncNotices services={["classroom"]} />
      {:else if ws.materials.error && data}
        <div class="problem" role="status">
          <Icon name="warning-circle" size={14} />
          <span>{serviceMessage(ws.materials.error)}</span>
          <Button
            size="sm"
            variant="ghost"
            icon="arrows-clockwise"
            loading={ws.materials.loading}
            onclick={() => ws.materials.load()}>{t("Try again")}</Button
          >
        </div>
      {/if}

      {#if loading}
        <div
          class="list skeletons"
          role="status"
          aria-label={t("Loading materials")}
        >
          {#each [72, 58, 66, 50] as width (width)}
            <div class="skeleton-row">
              <span class="skeleton" style="width: 2.25rem; height: 1.125rem"
              ></span>
              <span class="skeleton" style="width: {width}%; height: 1rem"
              ></span>
            </div>
          {/each}
        </div>
      {:else if !data}
        {#if ws.classroomState !== "failed"}
          <EmptyState icon="books" title={t("Materials are unavailable")}>
            {ws.materials.error
              ? serviceMessage(ws.materials.error)
              : t("Classroom did not return your courses.")}
            {#snippet action()}
              {#if ws.classroomState === "connected"}
                <Button
                  size="sm"
                  variant="secondary"
                  icon="arrows-clockwise"
                  loading={ws.materials.loading}
                  onclick={() => ws.materials.load()}>{t("Try again")}</Button
                >
              {/if}
            {/snippet}
          </EmptyState>
        {/if}
      {:else if !posted.length}
        <EmptyState icon="books" title={t("No materials yet")}>
          {data.courses.length
            ? t("Nothing posted this semester.")
            : t("Classroom lists no courses for this semester.")}
        </EmptyState>
      {:else}
        <div class="master" class:has-detail={wide.current}>
          <section class="courses" aria-label={t("Courses")}>
            <div class="search">
              <SearchField
                bind:value={query}
                bind:ref={search}
                label={t("Filter materials")}
                placeholder={t("Filter by name or course")}
                shortcut="/"
              />
              <span class="search-rule" aria-hidden="true"></span>
            </div>

            {#if searching && !wide.current}
              <div class="list results">{@render results()}</div>
            {:else}
              <ul class="list">
                <li>
                  <CourseListItem
                    title={t("Latest")}
                    active={wide.current && !searching && selected === "latest"}
                    onclick={() => select("latest")}
                  >
                    {#snippet lead()}
                      <span class="lead-icon"
                        ><Icon name="clock" size={14} /></span
                      >
                    {/snippet}
                    {#snippet sub()}{t("Newest first")}{/snippet}
                    {#snippet trail()}<span class="count num">{total}</span
                      >{/snippet}
                  </CourseListItem>
                </li>
                {#each [...posted, ...empty] as course (course.id)}
                  {@const count = materialCount(course)}
                  {@const changed = lastChange([course])}
                  <li>
                    <CourseListItem
                      name={course.name}
                      title={courseName(course)}
                      active={wide.current &&
                        !searching &&
                        selected === course.id}
                      muted={!count}
                      onclick={() => select(course.id)}
                    >
                      {#snippet sub()}
                        {#if !count}
                          {t("Nothing posted yet")}
                        {:else if changed !== null}
                          <span class="num"
                            >{t("Updated {date}", {
                              date: when(changed),
                            })}</span
                          >
                        {/if}
                      {/snippet}
                      {#snippet trail()}
                        {#if count}<span class="count num">{count}</span>{/if}
                      {/snippet}
                    </CourseListItem>
                  </li>
                {/each}
              </ul>
            {/if}
          </section>

          {#if wide.current}
            <section class="pane" aria-labelledby="pane-title">
              <header
                class="pane-head"
                class:plain-head={searching || selected === "latest"}
              >
                {#if searching}
                  <span class="head-icon" aria-hidden="true"
                    ><Icon name="magnifying-glass" size={18} /></span
                  >
                  <div class="head-text">
                    <h2 id="pane-title" class="plain">{t("Search results")}</h2>
                    <p class="num">
                      {t(
                        matchTotal === 1 ? "{count} match" : "{count} matches",
                        {
                          count: matchTotal,
                        },
                      )}
                    </p>
                  </div>
                {:else if selected === "latest"}
                  <span class="head-icon" aria-hidden="true"
                    ><Icon name="clock" size={18} /></span
                  >
                  <div class="head-text">
                    <h2 id="pane-title" class="plain">{t("Latest")}</h2>
                    <p>{t("Newest first")}</p>
                  </div>
                {:else if selectedCourse}
                  <CourseTag name={selectedCourse.name} />
                  <div class="head-text">
                    <h2 id="pane-title">{courseName(selectedCourse)}</h2>
                    {#if selectedCourse.sections.length}
                      <p class="num">
                        {summary(
                          materialCount(selectedCourse),
                          lastChange([selectedCourse]),
                        )}
                      </p>
                    {/if}
                  </div>
                  {#if selectedCourse.sections.length || selectedCourse.url}
                    <div class="pane-actions">
                      {#if selectedCourse.sections.length}
                        <Segmented
                          value={courseOrder}
                          onchange={setCourseOrder}
                          options={sortOptions}
                          label={t("Sort materials")}
                          size="sm"
                        />
                      {/if}
                      {#if selectedCourse.url}
                        <a
                          class="ext"
                          href={selectedCourse.url}
                          target="_blank"
                          rel="noopener noreferrer"
                          onclick={(event) =>
                            ws.openExternal(event, selectedCourse.url)}
                          >{t("Open in Classroom")}
                          <Icon name="arrow-square-out" size={14} /></a
                        >
                      {/if}
                    </div>
                  {/if}
                {/if}
              </header>
              {#key searching ? "search" : `${selected}:${courseOrder}`}
                <div class="pane-body swap">
                  {#if searching}
                    {@render results()}
                  {:else if selected !== null}
                    {@render body(selected)}
                  {/if}
                </div>
              {/key}
            </section>
          {/if}
        </div>
      {/if}

      <p class="sr-only" aria-live="polite">
        {#if searching}
          {t(matchTotal === 1 ? "{count} match" : "{count} matches", {
            count: matchTotal,
          })}
        {/if}
      </p>
    </div>
  </div>
{/if}

<style>
  /* Presensi's frame: the list on the left, the open course beside it. */
  .content {
    display: grid;
    gap: var(--space-4);
    max-width: 128rem;
    padding: var(--space-4) var(--page-gutter) 0;
  }
  .item.downloading {
    opacity: 0.6;
    pointer-events: none;
  }
  .problem {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .problem span {
    flex: 1;
    min-width: 12rem;
  }
  .master {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
    gap: var(--space-5);
  }
  .master.has-detail {
    grid-template-columns: minmax(18rem, 0.9fr) minmax(0, 1.1fr);
  }
  @media (min-width: 76rem) {
    .master.has-detail {
      grid-template-columns: minmax(20rem, 27rem) minmax(0, 1fr);
      column-gap: var(--space-8);
    }
  }
  .courses {
    display: grid;
    gap: var(--space-3);
    min-width: 0;
  }
  .master.has-detail .courses {
    position: sticky;
    top: calc(var(--header-height) + var(--space-4));
    align-self: start;
    grid-template-rows: auto minmax(0, 1fr);
    max-height: calc(100dvh - var(--header-height) - var(--space-8));
  }
  .master.has-detail .courses > .list {
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .list {
    margin: 0;
    padding: var(--space-1);
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }
  /* Search results carry their own bands, edge to edge. */
  .list.results {
    padding: 0;
    overflow: hidden;
  }
  .skeleton-row {
    display: flex;
    gap: var(--space-3);
    padding: var(--space-3);
  }
  /* The filter's stuck hairline, drawn only on a phone. */
  .search-rule {
    display: none;
  }
  .lead-icon {
    display: inline-grid;
    place-items: center;
    flex: none;
    min-width: 2.25rem;
    color: var(--fg-muted);
  }
  .count {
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
  @media (max-width: 47.99rem) {
    /* Under the phone's top bar, which is as tall as the status bar too. */
    .sub-topbar {
      top: calc(3rem + env(safe-area-inset-top));
      min-height: 2.75rem;
    }
    /* The filter stays in reach under the top bar as the courses scroll,
       on a strip of the bar's own glass; a hairline parts it from the list
       once the list runs under it. */
    .master:not(.has-detail) .search {
      position: sticky;
      top: calc(3rem + env(safe-area-inset-top));
      z-index: 10;
      container-type: scroll-state;
      margin: calc(var(--space-2) * -1) calc(var(--page-gutter) * -1);
      padding: var(--space-2) var(--page-gutter);
      background: color-mix(
        in oklch,
        var(--bg) var(--bar-fill, 92%),
        transparent
      );
      -webkit-backdrop-filter: var(--bar-blur);
      backdrop-filter: var(--bar-blur);
    }
    .search-rule {
      display: block;
      position: absolute;
      inset: auto 0 0;
      border-bottom: 1px solid var(--line);
      opacity: 0;
      transition: opacity var(--dur-1) var(--ease-out);
    }
    @container scroll-state(stuck: top) {
      .search-rule {
        opacity: 1;
      }
    }
    .pane-head {
      padding: var(--space-4);
    }
    .pane :global(.band) {
      padding-inline: var(--space-4);
    }
    .pane .item {
      padding-inline: var(--space-4);
    }
    /* The sort gets its own row under the course name: drawn across it,
       not left floating at the far end. */
    .pane-actions {
      flex: 1 1 100%;
      margin-inline-start: 0;
    }
    .pane-actions :global(.segmented) {
      display: flex;
      flex: 1;
    }
    .pane-actions :global(.segmented button) {
      flex: 1 1 0;
    }
  }
  @media (pointer: coarse) {
    .back {
      min-height: var(--target-touch);
    }
  }

  .pane {
    min-width: 0;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    background: var(--surface);
    overflow: hidden;
  }
  .pane-head {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5);
    border-bottom: 1px solid var(--line);
  }
  .pane-head.plain-head {
    align-items: center;
  }
  .pane-head :global(.tag) {
    margin-top: 0.3125rem;
  }
  /* Flush-left icon aligned vertically with the Latest / Search title block. */
  .head-icon {
    display: inline-grid;
    place-items: center;
    flex: none;
    color: var(--fg-muted);
  }
  .head-text {
    flex: 1 1 12rem;
    min-width: 0;
  }
  .pane-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    margin-inline-start: auto;
    align-self: center;
  }
  /* The serif names the one course a view is about; views keep Geist. */
  .pane-head h1,
  .pane-head h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-xl);
    font-weight: 400;
    line-height: 1.2;
    letter-spacing: -0.01em;
  }
  .pane-head h1.plain,
  .pane-head h2.plain {
    font-family: var(--font-sans);
    font-size: var(--text-base);
    font-weight: 600;
    letter-spacing: 0;
  }
  .pane-head p {
    margin: var(--space-0-5) 0 0;
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .ext {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-1);
    height: 1.75rem;
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    color: var(--fg-muted);
    font-size: var(--text-xs);
    font-weight: 500;
    transition:
      background-color var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .ext:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .pane :global(.band) {
    padding-inline: var(--space-5);
  }
  .pane .item {
    padding-inline: var(--space-5);
  }
  .swap {
    animation: overlay-in var(--dur-2) var(--ease-out) both;
  }
  .group + .group {
    border-top: 1px solid var(--line);
  }
  .items {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .items li + li {
    border-top: 1px solid var(--line);
  }

  /* A row as Assignments draws one: glyph, what it is, when it changed. */
  .item {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    /* Centred like Assignments' rows: a one-line title sits level with its
       date and cue instead of hugging the top of the row. */
    align-items: center;
    gap: var(--space-3);
    min-height: 3rem;
    padding: var(--space-2-5) var(--space-4);
    color: var(--fg);
    text-decoration: none;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  a.item:hover {
    background: var(--hover);
  }
  a.item:focus-visible {
    outline-offset: -2px;
  }
  .glyph {
    display: grid;
    color: var(--fg-muted);
  }
  .what {
    display: grid;
    gap: 0.1875rem;
    min-width: 0;
  }
  .name {
    font-size: var(--text-sm);
    font-weight: 500;
    line-height: 1.35;
    overflow-wrap: anywhere;
  }
  .sub {
    row-gap: var(--space-0-5);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .part {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .variants {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1);
    margin-block: var(--space-0-5);
  }
  .variant-label {
    margin-inline-end: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-xs);
  }
  .variant {
    padding: 0.0625rem var(--space-2);
    border: 1px solid var(--line);
    border-radius: var(--radius-xs);
    color: var(--fg);
    font-size: var(--text-xs);
    font-weight: 500;
    text-decoration: none;
    transition:
      background-color var(--dur-1) var(--ease-out),
      border-color var(--dur-1) var(--ease-out);
  }
  a.variant:hover {
    border-color: var(--line-strong);
    background: var(--hover);
  }
  .trail-col {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    flex: none;
  }
  .when {
    color: var(--fg-muted);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
  .when.recent {
    color: var(--fg);
    font-weight: 500;
  }
  .cue {
    display: inline-grid;
    place-items: center;
    width: 1rem;
    color: var(--fg-muted);
    opacity: 0.45;
    transition:
      opacity var(--dur-1) var(--ease-out),
      color var(--dur-1) var(--ease-out);
  }
  .cue.busy,
  a.item:hover .cue,
  a.item:focus-visible .cue {
    opacity: 1;
    color: var(--fg);
  }
  @media (hover: none) {
    .cue {
      opacity: 0.7;
    }
  }
  @media (pointer: coarse) {
    .variant {
      display: inline-grid;
      align-items: center;
      min-height: var(--target-touch);
      padding-inline: var(--space-3);
    }
  }
  /* A phone row is too narrow for the label and every choice on one line:
     the label goes above, so the choices stay together on the next. */
  @media (max-width: 47.99rem) {
    .variant-label {
      flex-basis: 100%;
    }
  }
</style>
