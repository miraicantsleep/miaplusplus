<script lang="ts">
  import { t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import SearchField from "$lib/components/ui/SearchField.svelte";
  import { backToSearch, pageShortcut } from "$lib/workspace/keys";
  import CourseCard from "$lib/workspace/materials/CourseCard.svelte";
  import { latestHref, postedFirst } from "$lib/workspace/materials/courses";
  import MaterialItem from "$lib/workspace/materials/MaterialItem.svelte";
  import {
    filterMaterials,
    materialCount,
    materialRows,
    rowKey,
  } from "$lib/workspace/materials/materials";
  import MaterialsState from "$lib/workspace/materials/MaterialsState.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /**
   * Materials, a page for each course: this one shows the courses with what
   * was posted last in each, and finds a material in any of them.
   */
  const ws = getWorkspace();

  let query = $state("");
  let search = $state<HTMLInputElement>();
  function clearSearch() {
    query = "";
    backToSearch(search);
  }

  const courses = $derived(postedFirst(ws.courseMaterials?.courses ?? []));
  const matches = $derived(
    filterMaterials(courses, query, (course) => ws.classroomText(course.name)),
  );
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key !== "/" || !pageShortcut(event, ws)) return;
    event.preventDefault();
    search?.focus();
  }}
/>

<PageHeader title={t("Materials")}>
  {#snippet toolbar()}
    <div class="search">
      <SearchField
        bind:value={query}
        bind:ref={search}
        label={t("Filter materials")}
        placeholder={t("Filter by name or course")}
        shortcut="/"
      />
    </div>
  {/snippet}
</PageHeader>

<div class="page-body">
  <MaterialsState>
    {#snippet waiting()}
      <section class="section">
        <header class="section-head"><h2>{t("Courses")}</h2></header>
        <div class="cards" role="status" aria-label={t("Loading materials")}>
          {#each { length: 6 } as _, index (index)}
            <span class="skeleton"></span>
          {/each}
        </div>
      </section>
    {/snippet}

    {#if query.trim()}
      {#if matches.length}
        <div class="rows icons">
          {#each matches as course (course.id)}
            <section aria-labelledby="match-{course.id}">
              <h2 class="band found" id="match-{course.id}">
                <CourseTag name={ws.classroomIdentity(course.name)} size="sm" />
                {ws.classroomName(course.name)}<span class="n num"
                  >{materialCount(course)}</span
                >
              </h2>
              <ul>
                {#each course.sections as section, index (index)}
                  {#each materialRows(section.materials) as row (rowKey(row))}
                    <li><MaterialItem {row} {course} {section} /></li>
                  {/each}
                {/each}
              </ul>
            </section>
          {/each}
        </div>
      {:else}
        <EmptyState icon="magnifying-glass" title={t("No materials match")}>
          {t("Nothing matches “{query}”.", { query: query.trim() })}
          {#snippet action()}
            <Button onclick={clearSearch}>{t("Clear search")}</Button>
          {/snippet}
        </EmptyState>
      {/if}
    {:else if courses.some(materialCount)}
      <section class="section" aria-labelledby="courses-title">
        <header class="section-head">
          <h2 id="courses-title">
            {t("Courses")}<span class="n num">{courses.length}</span>
          </h2>
          <a class="more" href={latestHref}
            >{t("Latest")}<Icon name="arrow-right" size={16} class="nudge" /></a
          >
        </header>
        <ul class="cards">
          {#each courses as course, index (course.id)}
            <li class="enter" style:--i={index}><CourseCard {course} /></li>
          {/each}
        </ul>
      </section>
    {:else}
      <EmptyState icon="books" title={t("No materials yet")}>
        {courses.length
          ? t("Nothing posted this semester.")
          : t("Classroom lists no courses for this semester.")}
      </EmptyState>
    {/if}
  </MaterialsState>
</div>

<style>
  .search {
    flex: 1;
  }
  .found {
    align-items: center;
    gap: var(--space-3);
  }
</style>
