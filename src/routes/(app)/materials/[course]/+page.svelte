<script lang="ts">
  import { page } from "$app/state";
  import { t } from "$lib/i18n/locale.svelte";
  import CourseSwitcher from "$lib/components/course/CourseSwitcher.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import Segmented from "$lib/components/ui/Segmented.svelte";
  import {
    courseHref,
    switcherCourses,
  } from "$lib/workspace/materials/courses";
  import MaterialItem from "$lib/workspace/materials/MaterialItem.svelte";
  import {
    lastChange,
    materialCount,
    orderedSections,
    rowKey,
    sectionTitle,
    type MaterialSort,
  } from "$lib/workspace/materials/materials";
  import MaterialsState from "$lib/workspace/materials/MaterialsState.svelte";
  import { itemSummary } from "$lib/workspace/materials/summary";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /** Everything one course's lecturers posted, section by section. */
  const ws = getWorkspace();
  const course = $derived(
    ws.courseMaterials?.courses.find(
      (item) => String(item.id) === page.params.course,
    ),
  );
  const name = $derived(course ? ws.classroomName(course.name) : "");

  const orderKey = "miaplusplus.materials.order";
  function savedOrder(): MaterialSort {
    try {
      return localStorage.getItem(orderKey) === "newest" ? "newest" : "oldest";
    } catch {
      return "oldest";
    }
  }
  let order = $state<MaterialSort>(savedOrder());
  function saveOrder(next: MaterialSort) {
    try {
      localStorage.setItem(orderKey, next);
    } catch {
      // Optional preference only.
    }
  }
</script>

{#snippet heading()}
  <CourseSwitcher
    current={course ? courseHref(course) : ""}
    courses={switcherCourses(ws)}
  />
{/snippet}

<PageHeader
  title={name || t("Materials")}
  pending={!ws.courseMaterials && ws.materialsLoading}
  back={{ href: "/materials", label: t("Materials") }}
  heading={course ? heading : undefined}
>
  {#snippet context()}
    {#if course?.sections.length}
      <span class="num"
        >{itemSummary(
          materialCount(course),
          lastChange([course]),
          ws.today,
        )}</span
      >
    {/if}
  {/snippet}
  {#snippet actions()}
    {#if course?.sections.length}
      <Segmented
        bind:value={order}
        onchange={saveOrder}
        label={t("Sort materials")}
        options={[
          { value: "oldest", label: t("Oldest") },
          { value: "newest", label: t("Newest") },
        ]}
      />
    {/if}
    {#if course?.url}
      <Button
        href={course.url}
        target="_blank"
        rel="noopener noreferrer"
        iconRight="arrow-square-out"
        onclick={(event: MouseEvent) => ws.openExternal(event, course.url)}
        >{t("Open in Classroom")}</Button
      >
    {/if}
  {/snippet}
</PageHeader>

<div class="page-body">
  <MaterialsState>
    {#snippet waiting()}
      <RowSkeletons icons label={t("Loading materials")} count={6} />
    {/snippet}

    {#if !course}
      <EmptyState icon="books" title={t("Course not found")}>
        {t("This course is not in your current Classroom list.")}
        {#snippet action()}
          <Button href="/materials">{t("Back to Materials")}</Button>
        {/snippet}
      </EmptyState>
    {:else if !course.sections.length}
      <EmptyState icon="books" title={t("Nothing posted yet")}>
        {t("Materials appear here once your lecturer posts them on Classroom.")}
      </EmptyState>
    {:else}
      <div class="rows icons">
        {#each orderedSections(course.sections, order) as { section, rows }, index (index)}
          {@const title = sectionTitle(section)}
          <section aria-label={title || undefined}>
            {#if title}
              <h2 class="band">
                {title}<span class="n num">{section.materials.length}</span>
              </h2>
            {/if}
            <ul>
              {#each rows as row (rowKey(row))}
                <li><MaterialItem {row} {course} /></li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
    {/if}
  </MaterialsState>
</div>
