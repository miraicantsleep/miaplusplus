<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import { errorMessage } from "$lib/errors";
  import { locale, serviceMessage, t } from "$lib/i18n/locale.svelte";
  import Button from "$lib/components/ui/Button.svelte";
  import EmptyState from "$lib/components/ui/EmptyState.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";
  import { formatDay, formatJakartaTime } from "$lib/workspace/data";
  import { courseHref } from "$lib/workspace/materials/courses";
  import {
    changedLabel,
    jakartaDateOf,
    materialLook,
    materialRows,
    sectionTitle,
    type Material,
    type MaterialRow,
  } from "$lib/workspace/materials/materials";
  import MaterialsState from "$lib/workspace/materials/MaterialsState.svelte";
  import {
    materialAction,
    materialHref,
  } from "$lib/workspace/materials/open.svelte";
  import ReaderArticle, {
    type MaterialPageContent,
  } from "$lib/workspace/materials/ReaderArticle.svelte";
  import ReaderProgress from "$lib/workspace/materials/ReaderProgress.svelte";
  import ReaderVariants from "$lib/workspace/materials/ReaderVariants.svelte";
  import PageHeader from "$lib/workspace/shell/PageHeader.svelte";
  import { getWorkspace } from "$lib/workspace/workspace.svelte";

  /** One Classroom page, such as a lab guide, to read inside the app. */
  const ws = getWorkspace();

  const param = (name: string) =>
    Number(page.url.searchParams.get(name) ?? NaN);
  const courseId = $derived(param("course"));
  const materialId = $derived(param("id"));

  const courses = $derived(ws.courseMaterials?.courses ?? []);
  const course = $derived(
    courses.find(({ id }) => id === courseId) ??
      courses.find(({ sections }) =>
        sections.some(({ materials }) =>
          materials.some(({ id }) => id === materialId),
        ),
      ),
  );

  /** The course's pages in Classroom's order, with the versions of one page
   *  in a single row, as the course's own list has them. */
  const rows = $derived(
    (course?.sections ?? []).flatMap(({ materials }) =>
      materialRows(
        materials.filter((item) => materialAction(ws, item) === "read"),
      ),
    ),
  );
  const pagesIn = (row: MaterialRow) =>
    row.kind === "set"
      ? row.variants.map(({ material }) => material)
      : [row.material];
  const index = $derived(
    rows.findIndex((row) => pagesIn(row).some(({ id }) => id === materialId)),
  );
  const material = $derived(
    index < 0
      ? undefined
      : pagesIn(rows[index]).find(({ id }) => id === materialId),
  );
  const variants = $derived.by(() => {
    const row = rows[index];
    return row?.kind === "set" ? row : undefined;
  });
  /** The part of the course it was posted in, which tells apart the pages
   *  a lecturer names the same every week. */
  const section = $derived.by(() => {
    const posted = course?.sections.find(({ materials }) =>
      materials.some(({ id }) => id === materialId),
    );
    return posted && sectionTitle(posted);
  });

  /** A phone has one line of controls, so beside the versions the way to
   *  Classroom is only its icon. */
  const phone = new MediaQuery("(max-width: 47.99rem)");
  const classroom = $derived.by(() => {
    const url = material?.url;
    if (!url) return null;
    return {
      href: url,
      target: "_blank",
      rel: "noopener noreferrer",
      onclick: (event: MouseEvent) => ws.openExternal(event, url),
    };
  });

  /** Pages read since the reader opened, so going back to one is instant. */
  const cache = new Map<string, MaterialPageContent>();
  let content = $state.raw<MaterialPageContent | null>(null);
  let error = $state("");
  let requestId = 0;

  async function load(target: Material) {
    const id = ++requestId;
    const known = ws.demo ? samplePage(target) : cache.get(target.url);
    content = known ?? null;
    error = "";
    if (known) return;
    try {
      const fetched = await invoke<MaterialPageContent>(
        "classroom_get_material_page",
        { url: target.url },
      );
      cache.set(target.url, fetched);
      if (id === requestId) content = fetched;
    } catch (cause) {
      if (id === requestId)
        error = errorMessage(
          cause,
          "Classroom could not open this page. Please try again.",
        );
    }
  }
  $effect(() => {
    if (material) void load(material);
  });

  /** A lab guide for the browser preview, which has no Classroom to ask. */
  function samplePage({
    id,
    name,
    url,
    updatedAt,
  }: Material): MaterialPageContent {
    const network = `192.168.${id % 100}`;
    const saved =
      updatedAt &&
      `${formatDay(jakartaDateOf(updatedAt), {
        weekday: "long",
        day: "numeric",
        month: "long",
        year: "numeric",
      })}, ${formatJakartaTime(new Date(updatedAt * 1000))}`;
    return {
      title: name,
      modified: saved ? `Last modified: ${saved}` : null,
      url,
      blocks: [
        {
          type: "paragraph",
          runs: [
            {
              text: "In this lab you split one network into three subnets and prove that they can reach each other. Bring a laptop with ",
            },
            {
              text: "Cisco Packet Tracer",
              href: "https://www.netacad.com/cisco-packet-tracer",
            },
            {
              text: " installed, and read the whole guide before you start: you have 100 minutes.",
            },
          ],
        },
        { type: "heading", level: 3, text: "Subnet allocation" },
        {
          type: "paragraph",
          runs: [
            { text: "Your group works in " },
            { text: `${network}.0/24`, code: true },
            { text: ". The first usable address of a segment is its gateway." },
          ],
        },
        {
          type: "table",
          headers: ["Segment", "Prefix", "Usable hosts"],
          rows: [
            ["Lab A", `${network}.0/26`, "62"],
            ["Lab B", `${network}.64/26`, "62"],
            ["Management", `${network}.128/28`, "14"],
          ],
        },
        { type: "heading", level: 3, text: "Steps" },
        {
          type: "list",
          ordered: true,
          items: [
            [
              { text: "Draw the topology in Packet Tracer: " },
              { text: "one router, two switches and four PCs", strong: true },
              { text: "." },
            ],
            [
              {
                text: "Put each segment in a VLAN of its own and give every PC an address from the table.",
              },
            ],
            [
              { text: "Verify gateway reachability using " },
              { text: "ping -c 4", code: true },
              { text: " between every VLAN." },
            ],
          ],
        },
        { type: "heading", level: 4, text: "Check the gateways" },
        {
          type: "code",
          text: `ping -c 4 ${network}.1\nping -c 4 ${network}.65\ntraceroute ${network}.129`,
        },
        {
          type: "quote",
          text: "If a ping fails, check the default gateway on the PC before you change the router.",
        },
        { type: "heading", level: 3, text: "What to hand in" },
        {
          type: "list",
          ordered: false,
          items: [
            [{ text: "The Packet Tracer file with your group number in it." }],
            [
              {
                text: "A report of at most four pages with the configuration table and a screenshot of every ping.",
              },
            ],
          ],
        },
        {
          type: "paragraph",
          runs: [
            {
              text: "Upload both before the deadline listed on Classroom.",
            },
          ],
        },
      ],
    };
  }
</script>

{#snippet toolbar()}
  {#if course && variants}
    <ReaderVariants set={variants} current={materialId} courseId={course.id} />
    {#if classroom && phone.current}
      <IconButton
        {...classroom}
        icon="arrow-square-out"
        label={t("Open in Classroom")}
        class="classroom"
      />
    {/if}
    <ReaderProgress />
  {/if}
{/snippet}

{#snippet actions()}
  {#if classroom}
    <Button {...classroom} iconRight="arrow-square-out"
      >{t("Open in Classroom")}</Button
    >
  {/if}
{/snippet}

{#snippet waiting()}
  <div class="waiting" role="status" aria-label={t("Loading page")}>
    <span class="skeleton title"></span>
    {#each [96, 100, 92, 58] as width (width)}
      <span class="skeleton" style:width="{width}%"></span>
    {/each}
  </div>
{/snippet}

<div class="reader">
  {#if !variants}<ReaderProgress />{/if}
  <PageHeader
    title={variants?.name ?? material?.name ?? t("Materials")}
    pending={!ws.courseMaterials && ws.materialsLoading}
    back={course
      ? { href: courseHref(course), label: ws.classroomName(course.name) }
      : { href: "/materials", label: t("Materials") }}
    toolbar={variants ? toolbar : undefined}
    actions={variants && phone.current ? undefined : actions}
  >
    {#snippet context()}
      {#if material}
        {#if section}<span>{section}</span>{/if}
        <span>{t(materialLook(material).label)}</span>
        {#if material.updatedAt !== null}
          <time
            class="num"
            datetime={new Date(material.updatedAt * 1000).toISOString()}
            >{changedLabel(material.updatedAt, ws.today, locale.language)}</time
          >
        {/if}
      {/if}
    {/snippet}
  </PageHeader>

  <div class="page-body">
    <MaterialsState {waiting}>
      {#if !course || !material}
        <EmptyState icon="books" title={t("Page not found")}>
          {t("This material is not in your current Classroom list.")}
          {#snippet action()}
            <Button href="/materials">{t("Back to Materials")}</Button>
          {/snippet}
        </EmptyState>
      {:else if !content && !error}
        {@render waiting()}
      {:else}
        {#if !content}
          <EmptyState icon="cloud-slash" title={t("Could not read page")}>
            {serviceMessage(error)}
            {#snippet action()}
              <Button icon="arrows-clockwise" onclick={() => load(material)}
                >{t("Try again")}</Button
              >
            {/snippet}
          </EmptyState>
        {:else if content.blocks.length}
          <ReaderArticle {content} />
        {:else}
          <EmptyState icon="books" title={t("Could not read page")}>
            {t(
              "This page has no readable text. Open it in Classroom to view it.",
            )}
          </EmptyState>
        {/if}
        {@const before = rows[index - 1]}
        {@const after = rows[index + 1]}
        {#if before || after}
          <nav
            class="section"
            aria-labelledby="others-title"
            data-sveltekit-replacestate
          >
            <header class="section-head">
              <h2 id="others-title">{t("Other pages in this course")}</h2>
            </header>
            <ul class="rows icons">
              {#each [before, after] as row (row === before)}
                {#if row}
                  <li>
                    <a
                      class="row"
                      href={materialHref(pagesIn(row)[0], course.id)}
                    >
                      <span class="row-lead"
                        ><Icon
                          name={row === before ? "arrow-left" : "arrow-right"}
                          size={26}
                          class={row === before ? "nudge-back" : "nudge"}
                        /></span
                      >
                      <span class="row-main">
                        <span class="row-title"
                          >{row.kind === "set"
                            ? row.name
                            : row.material.name}</span
                        >
                        <span class="row-sub"
                          >{row === before ? t("Previous") : t("Next")}</span
                        >
                      </span>
                    </a>
                  </li>
                {/if}
              {/each}
            </ul>
          </nav>
        {/if}
      {/if}
    </MaterialsState>
  </div>
</div>

<style>
  /* A column for reading, narrower than a page of rows. */
  .reader {
    --page-edge: max(var(--page-gutter), calc((100% - 48rem) / 2));
    --page-end: var(--page-edge);
  }
  /* The icon ends on the page's edge, not the button around it. */
  .reader :global(.classroom) {
    margin-inline-end: calc((1.25rem - var(--control-md)) / 2);
  }
  .waiting {
    display: grid;
    gap: var(--space-3);
    max-width: 42rem;
  }
  .waiting .skeleton {
    height: 1.125rem;
  }
  .waiting .title {
    width: 45%;
    height: 1.5rem;
    margin-bottom: var(--space-2);
  }
</style>
