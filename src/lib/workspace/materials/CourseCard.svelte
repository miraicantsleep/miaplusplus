<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import { courseHref } from "./courses";
  import {
    changedLabel,
    isRecent,
    latestRows,
    materialCount,
    materialLook,
    rowKey,
    rowUpdatedAt,
    type CourseMaterials,
  } from "./materials";
  import { downloading, materialLink } from "./open.svelte";

  /**
   * One course on Materials: its name, which opens everything in it, over
   * what was posted there last, which opens by itself.
   */
  let { course }: { course: CourseMaterials } = $props();
  const ws = getWorkspace();

  const count = $derived(materialCount(course));
  const rows = $derived(latestRows([course]).map(({ row }) => row));
  const fresh = $derived(
    rows.filter((row) => isRecent(rowUpdatedAt(row), ws.today)).length,
  );
</script>

<article class="rows card">
  <a class="head" href={courseHref(course)}>
    <span class="top">
      <CourseTag name={ws.classroomIdentity(course.name)} />
      <span class="counts num">
        {#if fresh}<strong>{t("{count} new", { count: fresh })}</strong>{/if}
        {#if count}
          <span
            >{t(count === 1 ? "{count} item" : "{count} items", {
              count,
            })}</span
          >
        {/if}
      </span>
    </span>
    <h3>{ws.classroomName(course.name)}</h3>
  </a>
  {#if rows.length}
    <ul>
      {#each rows.slice(0, 3) as row (rowKey(row))}
        {@const material =
          row.kind === "set" ? row.variants[0].material : row.material}
        <!-- Which of its groups to open is asked on the course's page. -->
        {@const link =
          row.kind === "set"
            ? { href: courseHref(course) }
            : materialLink(ws, material, course.id)}
        {@const updated = rowUpdatedAt(row)}
        <li>
          <svelte:element this={link ? "a" : "div"} class="item" {...link}>
            {#if downloading.has(material.id)}
              <Spinner size={20} />
            {:else}
              <Icon name={materialLook(material).icon} size={20} />
            {/if}
            <span class="name"
              >{row.kind === "set" ? row.name : row.material.name}</span
            >
            {#if updated !== null}
              <time
                class="num"
                class:recent={isRecent(updated, ws.today)}
                datetime={new Date(updated * 1000).toISOString()}
                >{changedLabel(updated, ws.today, locale.language)}</time
              >
            {/if}
          </svelte:element>
        </li>
      {/each}
    </ul>
  {:else}
    <p>{t("Nothing posted yet")}</p>
  {/if}
</article>

<style>
  /* Cards beside each other share the line between name and items, however
     many lines a name takes. */
  .card {
    display: grid;
    /* A container could not share the rows of the cards beside it. */
    container-type: normal;
    grid-row: span 2;
    grid-template-rows: subgrid;
    grid-template-columns: minmax(0, 1fr);
    /* Where rows cannot be shared through two levels, as in Safari 16, the
       space a short card has over goes under its items. */
    align-content: start;
    row-gap: 0;
  }
  .head {
    display: grid;
    align-content: start;
    gap: var(--space-3);
    padding: var(--space-5) var(--inset);
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .head:hover,
  a.item:hover {
    background: var(--hover);
  }
  .card :focus-visible {
    outline-offset: -3px;
    border-radius: var(--radius-lg);
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .counts {
    display: flex;
    gap: var(--space-3);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .counts strong {
    color: var(--fg);
    font-weight: 500;
  }
  h3 {
    margin: 0;
    font: 400 var(--text-lg) / 1.2 var(--font-display);
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }
  .card > ul {
    padding-block: var(--space-2);
  }
  .card li + li {
    border: 0;
  }
  .item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 2.5rem;
    padding: var(--space-1) var(--inset);
    color: var(--fg-muted);
    font-size: var(--text-sm);
    transition: background-color var(--dur-1) var(--ease-out);
  }
  .item > :global(svg) {
    flex: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--fg);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .recent {
    color: var(--fg);
    font-weight: 500;
  }
  p {
    margin: 0;
    padding: var(--space-4) var(--inset);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  @media (pointer: coarse) {
    .item {
      min-height: var(--target-touch);
    }
  }
  /* One card under the other: shorter ones leave more courses in view. */
  @media (max-width: 47.99rem) {
    .head {
      gap: var(--space-2);
      padding-block: var(--space-4);
    }
    li:nth-child(n + 3) {
      display: none;
    }
  }
</style>
