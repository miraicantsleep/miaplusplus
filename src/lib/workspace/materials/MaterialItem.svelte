<script lang="ts">
  import { locale, t } from "$lib/i18n/locale.svelte";
  import CourseTag from "$lib/components/course/CourseTag.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Spinner from "$lib/components/ui/Spinner.svelte";
  import { getWorkspace } from "../workspace.svelte";
  import {
    changedLabel,
    isRecent,
    materialLook,
    rowUpdatedAt,
    sectionTitle,
    type CourseMaterials,
    type MaterialRow,
    type MaterialSection,
  } from "./materials";
  import { downloading, materialAction, materialLink } from "./open.svelte";

  /**
   * One material as a row: what it is called, what it is, when it changed,
   * and an icon for what pressing it does. Files that differ only by group
   * share a row and are picked by their group.
   */
  let {
    row,
    course,
    showCourse = false,
    section,
  }: {
    row: MaterialRow;
    course: CourseMaterials;
    /** In a list across courses, says which one it is from. */
    showCourse?: boolean;
    /** Where no heading says it: the part of the course it was posted in,
     *  which tells apart files a lecturer names the same every week. */
    section?: MaterialSection;
  } = $props();
  const ws = getWorkspace();

  const first = $derived(
    row.kind === "set" ? row.variants[0].material : row.material,
  );
  const look = $derived(materialLook(first));
  const updated = $derived(rowUpdatedAt(row));
  const place = $derived(section && sectionTitle(section));
  const single = $derived(row.kind === "single" ? row.material : null);
  const action = $derived(single && materialAction(ws, single));
  const link = $derived(single && materialLink(ws, single, course.id));
  const icons = {
    read: "caret-right",
    download: "download-simple",
    browse: "arrow-square-out",
  } as const;
</script>

{#snippet when()}
  {#if updated !== null}
    <time
      class="num"
      class:recent={isRecent(updated, ws.today)}
      datetime={new Date(updated * 1000).toISOString()}
      >{changedLabel(updated, ws.today, locale.language)}</time
    >
  {/if}
{/snippet}

<svelte:element this={link ? "a" : "div"} class="row" {...link}>
  <span class="row-lead"><Icon name={look.icon} size={26} /></span>
  <span class="row-main">
    <span class="row-title">{row.kind === "set" ? row.name : first.name}</span>
    <span class="row-sub facts">
      {#if showCourse}
        <span class="fact-course"
          ><CourseTag name={ws.classroomIdentity(course.name)} size="sm" /><span
            class="wide-only">{ws.classroomName(course.name)}</span
          ></span
        >
      {/if}
      <span class:wide-only={place}>{t(look.label)}</span>
      {@render when()}
      {#if place}<span>{place}</span>{/if}
    </span>
    {#if row.kind === "set"}
      <span class="variants">
        {#if row.label}<span class="label">{row.label}</span>{/if}
        {#each row.variants as { text, material } (material.id)}
          {@const link = materialLink(ws, material, course.id)}
          <svelte:element
            this={link ? "a" : "span"}
            class="variant tap num"
            {...link}>{text}</svelte:element
          >
        {/each}
      </span>
    {/if}
  </span>
  <span class="row-end">{@render when()}</span>
  <!-- Kept when there is nothing to press, so the dates stay in line. -->
  <span class="chev" aria-hidden="true">
    {#if single && downloading.has(single.id)}
      <Spinner size={20} />
    {:else if action}
      <Icon name={icons[action]} size={20} />
    {/if}
  </span>
</svelte:element>

<style>
  .recent {
    color: var(--fg);
    font-weight: 500;
  }
  .row-end {
    font-size: var(--text-sm);
  }
  .chev {
    display: grid;
    place-items: center;
    width: 1.25rem;
  }
  /* With room, the dates have a column of their own to run an eye down. */
  @container rows (min-width: 42rem) {
    .facts time {
      display: none;
    }
  }
  /* Folded, they join the facts, right after the tag so they still line up:
     the tag alone says which course, the icon alone what a file is, and a long
     place has the rest of the row to itself. */
  @container rows (max-width: 41.99rem) {
    .row-end,
    .chev:empty {
      display: none;
    }
    .facts {
      flex-wrap: nowrap;
    }
    .facts > :is(.fact-course, time) {
      flex: none;
    }
    .fact-course + :not(.wide-only),
    .fact-course + .wide-only + * {
      padding-inline-start: var(--space-2);
    }
    .fact-course + :not(.wide-only)::before,
    .fact-course + .wide-only + ::before {
      content: none;
    }
  }
  .variants {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding-block: var(--space-2) var(--space-1);
  }
  .label {
    margin-inline-end: var(--space-1);
    color: var(--fg-muted);
    font-size: var(--text-sm);
  }
  .variant {
    display: inline-grid;
    place-items: center;
    min-width: 2.75rem;
    height: var(--control-sm);
    padding-inline: var(--space-2-5);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    font-size: var(--text-sm);
    font-weight: 500;
    transition: background-color var(--dur-1) var(--ease-out);
  }
  a.variant:hover {
    background: var(--hover);
  }
  .variant[aria-busy] {
    opacity: 0.6;
  }
</style>
