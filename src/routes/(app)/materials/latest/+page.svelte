<script module lang="ts">
  /** Rows drawn at first, and again each time the end comes near. A semester
   *  has hundreds, and a phone takes seconds to draw them all at once. */
  const batch = 40;
  /** As many as there were when the page was left, so Back finds its place. */
  let drawn = batch;
</script>

<script lang="ts">
  import { navigating } from "$app/state";
  import { t } from "$lib/i18n/locale.svelte";
  import CourseSwitcher from "$lib/components/course/CourseSwitcher.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import RowSkeletons from "$lib/components/ui/RowSkeletons.svelte";
  import {
    latestHref,
    switcherCourses,
  } from "$lib/workspace/materials/courses";
  import MaterialItem from "$lib/workspace/materials/MaterialItem.svelte";
  import {
    latestBuckets,
    latestRows,
    rowKey,
    type LatestBucket,
  } from "$lib/workspace/materials/materials";
  import MaterialsState from "$lib/workspace/materials/MaterialsState.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /** Every course's materials in one list, last changed first. */
  const ws = getWorkspace();
  const buckets = $derived(
    latestBuckets(latestRows(ws.courseMaterials?.courses ?? []), ws.today),
  );

  let shown = $state(navigating.type === "popstate" ? drawn : batch);
  $effect(() => {
    drawn = shown;
  });
  const total = $derived(
    buckets.reduce((sum, { items }) => sum + items.length, 0),
  );
  const groups = $derived.by(() => {
    let room = shown;
    return buckets.flatMap((bucket) => {
      const rows = bucket.items.slice(0, room);
      room -= rows.length;
      return rows.length ? [{ bucket, rows }] : [];
    });
  });

  let end = $state<HTMLElement>();
  // Watched anew after every batch, so a fling to the end keeps going.
  $effect(() => {
    void shown;
    if (!end) return;
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) shown += batch;
      },
      { rootMargin: "0px 0px 1200px" },
    );
    observer.observe(end);
    return () => observer.disconnect();
  });

  function title(bucket: LatestBucket) {
    if (bucket.id === "recent") return t("Last 7 days");
    if (bucket.id === "earlier") return t("Earlier");
    // Undated means "saved before the course began" only where Classroom
    // gave that course's times.
    return bucket.items.every(({ course }) => course.dated)
      ? t("Before this semester")
      : t("No date");
  }
</script>

<PageHeader
  title={t("Latest")}
  back={{ href: "/materials", label: t("Materials") }}
>
  {#snippet heading()}
    <CourseSwitcher current={latestHref} courses={switcherCourses(ws)} />
  {/snippet}
</PageHeader>

<div class="page-body">
  <MaterialsState>
    {#snippet waiting()}
      <RowSkeletons icons label={t("Loading materials")} count={6} />
    {/snippet}

    {#if total}
      <div class="rows icons">
        {#each groups as { bucket, rows } (bucket.id)}
          <section aria-labelledby="bucket-{bucket.id}">
            <h2 class="band" id="bucket-{bucket.id}">
              {title(bucket)}<span class="n num">{bucket.items.length}</span>
            </h2>
            <ul>
              {#each rows as { course, section, row } (`${course.id}-${rowKey(row)}`)}
                <li><MaterialItem {row} {course} {section} showCourse /></li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
      {#if shown < total}<div bind:this={end}></div>{/if}
    {:else}
      <EmptyState icon="books" title={t("No materials yet")} />
    {/if}
  </MaterialsState>
</div>
